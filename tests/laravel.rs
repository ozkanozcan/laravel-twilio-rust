//! The Laravel Rust integration: provider, config section, container, channel and `twilio:test`.
#![cfg(feature = "laravel")]

use laravel::foundation::ApplicationBuilder;
use laravel::notification;
use laravel::notification::Receives;
use laravel::testing::prelude::*;
use laravel_twilio::{
    CallMessage, SmsMessage, Twilio, TwilioClient, TwilioConfig, TwilioMessage, TwilioServiceProvider,
};
use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const TOKEN: &str = "test_token_123";

struct User {
    phone: Option<&'static str>,
}

impl Receives<Twilio> for User {
    fn route(&self) -> Option<String> {
        self.phone.map(str::to_owned)
    }
}

struct Approved;

#[notification]
impl Approved {
    #[via(Twilio)]
    fn twilio(&self, _user: &User) -> TwilioMessage {
        SmsMessage::create("Approved!")
            .media_url("https://example.com/a.png")
            .into()
    }
}

struct Ring;

#[notification]
impl Ring {
    #[via(Twilio)]
    fn twilio(&self, _user: &User) -> TwilioMessage {
        CallMessage::create("https://example.com/twiml").into()
    }
}

struct Empty;

#[notification]
impl Empty {
    #[via(Twilio)]
    fn twilio(&self, _user: &User) -> TwilioMessage {
        SmsMessage::new().into()
    }
}

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(TwilioServiceProvider);
        })
        .with_envs([
            ("TWILIO_ACCOUNT_SID", "ACtest"),
            ("TWILIO_AUTH_TOKEN", TOKEN),
            ("TWILIO_FROM", "+15550001111"),
        ])
}

fn mocked(server: &MockServer) -> ApplicationBuilder {
    configure().with_env("TWILIO_API_URL", server.uri())
}

fn created(sid: &str) -> ResponseTemplate {
    ResponseTemplate::new(201).set_body_json(json!({ "sid": sid, "status": "queued" }))
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn the_client_is_resolved_from_the_container(app: Application) -> laravel::Result<()> {
    let client = app.resolve::<TwilioClient>().await;

    assert_eq!(client.config().account_sid, "ACtest");
    assert_eq!(client.config().from.as_deref(), Some("+15550001111"));

    Ok(())
}

#[laravel::test]
async fn the_config_section_reads_the_php_environment_variables() {
    let app = configure()
        .with_envs([
            ("TWILIO_ENABLED", "false"),
            ("TWILIO_USERNAME", "SKkey"),
            ("TWILIO_PASSWORD", "keysecret"),
            ("TWILIO_ALPHA_SENDER", "ACME"),
            ("TWILIO_SMS_SERVICE_SID", "MG123"),
            ("TWILIO_SHORTEN_URLS", "true"),
            ("TWILIO_DEBUG_TO", "+19998887777"),
            ("TWILIO_IGNORED_ERROR_CODES", "30008"),
            ("TWILIO_API_URL", "https://mirror.example"),
            ("TWILIO_TIMEOUT", "5"),
            ("TWILIO_CONNECT_TIMEOUT", "2"),
        ])
        .create();

    let section = app.config().section::<TwilioConfig>().clone();
    let settings = section.client_config();

    assert!(!settings.enabled);
    assert_eq!(settings.account_sid, "ACtest");
    assert_eq!(settings.auth_token.as_deref(), Some(TOKEN));
    assert_eq!(settings.username.as_deref(), Some("SKkey"));
    assert_eq!(settings.password.as_deref(), Some("keysecret"));
    assert_eq!(settings.alphanumeric_sender.as_deref(), Some("ACME"));
    assert_eq!(settings.sms_service_sid.as_deref(), Some("MG123"));
    assert!(settings.shorten_urls);
    assert_eq!(settings.debug_to.as_deref(), Some("+19998887777"));
    assert!(settings.is_ignored_error_code(30008));
    assert!(!settings.is_ignored_error_code(21608));
    assert_eq!(settings.api_url, "https://mirror.example");
    assert_eq!(settings.timeout.as_secs(), 5);
    assert_eq!(settings.connect_timeout.as_secs(), 2);

    let debug = format!("{section:?}");

    assert!(!debug.contains(TOKEN) && !debug.contains("keysecret"));
}

#[laravel::test]
async fn the_config_section_has_the_php_defaults() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(TwilioServiceProvider);
        })
        .create();

    let settings = app.config().section::<TwilioConfig>().client_config();

    assert!(settings.enabled);
    assert_eq!(settings.account_sid, "");
    assert!(settings.auth_token.is_none());
    assert!(settings.from.is_none());
    assert!(!settings.shorten_urls);
    assert!(settings.is_ignored_error_code(21608));
    assert!(settings.is_ignored_error_code(21408));
    assert_eq!(settings.api_url, "https://api.twilio.com");
    assert_eq!(settings.timeout.as_secs(), 30);
}

#[laravel::test(app = create)]
async fn the_channel_sends_the_notification_message_to_the_notifiable(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let fake = notification::fake();
    let user = User {
        phone: Some("+15558675309"),
    };

    notification::to(&user).send(Approved).await?;

    fake.assert_sent_to::<Approved>(&user);
    fake.assert_sent_to_where::<Approved>(&user, |sent| {
        sent.message::<Twilio>().is_some_and(|message| {
            matches!(message, TwilioMessage::Sms(sms) if sms.get_content() == "Approved!" && sms.get_media_urls().len() == 1)
        })
    });

    Ok(())
}

#[laravel::test(app = create)]
async fn a_notifiable_without_a_route_is_skipped(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let fake = notification::fake();
    let user = User { phone: None };

    notification::to(&user).send(Approved).await?;

    fake.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn a_real_send_posts_to_the_messages_endpoint() -> laravel::Result<()> {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/2010-04-01/Accounts/ACtest/Messages.json"))
        .respond_with(created("SM1"))
        .expect(1)
        .mount(&server)
        .await;

    let app = mocked(&server).create();
    let user = User {
        phone: Some("+15558675309"),
    };

    app.scope(async || notification::to(&user).send(Approved).await).await?;

    let requests = server.received_requests().await.unwrap_or_default();
    let body = String::from_utf8_lossy(&requests[0].body).into_owned();

    assert!(body.contains("To=%2B15558675309"));
    assert!(body.contains("Body=Approved%21"));
    assert!(body.contains("MediaUrl=https%3A%2F%2Fexample.com%2Fa.png"));

    Ok(())
}

#[laravel::test]
async fn a_call_notification_posts_to_the_calls_endpoint() -> laravel::Result<()> {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/2010-04-01/Accounts/ACtest/Calls.json"))
        .respond_with(created("CA1"))
        .expect(1)
        .mount(&server)
        .await;

    let app = mocked(&server).create();
    let user = User {
        phone: Some("+15558675309"),
    };

    app.scope(async || notification::to(&user).send(Ring).await).await?;

    Ok(())
}

#[laravel::test]
async fn a_disabled_channel_sends_nothing() -> laravel::Result<()> {
    let server = MockServer::start().await;
    let app = mocked(&server).with_env("TWILIO_ENABLED", "false").create();
    let user = User { phone: Some("+1") };

    app.scope(async || notification::to(&user).send(Approved).await).await?;

    assert!(server.received_requests().await.unwrap_or_default().is_empty());

    Ok(())
}

#[laravel::test]
async fn ignored_error_codes_are_swallowed_and_others_fail() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(400).set_body_json(json!({ "code": 21211, "message": "Invalid To" })))
        .mount(&server)
        .await;

    let user = User { phone: Some("+1") };
    let ignoring = mocked(&server).create();
    let strict = mocked(&server).with_env("TWILIO_IGNORED_ERROR_CODES", "99999").create();

    let swallowed = ignoring
        .scope(async || notification::to(&user).send(Approved).await)
        .await;
    let failed = strict
        .scope(async || notification::to(&user).send(Approved).await)
        .await;

    assert!(swallowed.is_ok());
    assert!(failed.is_err_and(|error| error.to_string().contains("21211")));
}

#[laravel::test]
async fn a_message_without_content_is_refused_where_it_is_built() {
    let app = configure().create();
    let user = User { phone: Some("+1") };

    let result = app.scope(async || notification::to(&user).send(Empty).await).await;

    assert!(result.is_err_and(|error| error.to_string().contains("needs a body")));
}

#[laravel::test]
async fn the_test_command_verifies_the_account_and_sends_a_message() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/2010-04-01/Accounts/ACtest.json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "sid": "ACtest", "friendly_name": "Acme Inc", "status": "active",
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/2010-04-01/Accounts/ACtest/Messages.json"))
        .respond_with(created("SM9"))
        .mount(&server)
        .await;

    let app = mocked(&server).create();

    app.command("twilio:test --to=+15558675309 --message=hello")
        .await
        .assert_successful()
        .assert_output_contains("Acme Inc")
        .assert_error_output_contains("[+15558675309] accepted");

    let requests = server.received_requests().await.unwrap_or_default();
    let body = String::from_utf8_lossy(&requests[1].body).into_owned();

    assert!(body.contains("Body=hello"));
}

#[laravel::test]
async fn the_test_command_supports_whatsapp_and_calls() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "sid": "ACtest" })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .respond_with(created("X1"))
        .mount(&server)
        .await;

    let app = mocked(&server).create();

    app.command("twilio:test --to=+1555 --whatsapp")
        .await
        .assert_successful();
    app.command("twilio:test --to=+1555 --call").await.assert_successful();

    let requests = server.received_requests().await.unwrap_or_default();
    let whatsapp = String::from_utf8_lossy(&requests[1].body).into_owned();
    let call = requests
        .iter()
        .find(|request| request.url.path().ends_with("Calls.json"));

    assert!(whatsapp.contains("To=whatsapp%3A%2B1555"));
    assert!(call.is_some_and(|request| String::from_utf8_lossy(&request.body).contains("Twiml=")));
}

#[laravel::test]
async fn the_test_command_skips_sending_without_a_recipient() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "sid": "ACtest" })))
        .mount(&server)
        .await;

    let app = mocked(&server).create();

    app.command("twilio:test")
        .await
        .assert_successful()
        .assert_error_output_contains("No recipient provided");

    assert_eq!(server.received_requests().await.unwrap_or_default().len(), 1);
}

#[laravel::test]
async fn the_test_command_fails_when_twilio_rejects_the_credentials() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(401).set_body_json(json!({
            "code": 20003, "message": "Authenticate", "status": 401,
        })))
        .mount(&server)
        .await;

    let app = mocked(&server).create();

    app.command("twilio:test")
        .await
        .assert_failed()
        .assert_error_output_contains("Could not connect to Twilio");
}

#[laravel::test]
async fn the_test_command_fails_when_the_message_is_refused() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "sid": "ACtest" })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(400).set_body_json(json!({ "code": 21211, "message": "Invalid To" })))
        .mount(&server)
        .await;

    let app = mocked(&server).create();

    app.command("twilio:test --to=bad")
        .await
        .assert_failed()
        .assert_error_output_contains("Failed to send test message");
}

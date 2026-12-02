//! Request building, auth and error handling of `TwilioClient`. Every request goes to a local
//! wiremock server, never to Twilio.

use std::collections::HashMap;

use laravel_twilio::{CallMessage, ChannelError, ClientConfig, Error, SmsMessage, TwilioClient, TwilioMessage};
use serde_json::{Value, json};
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const SID: &str = "ACtest";
const TOKEN: &str = "secret_token_xyz";

fn config(server: &MockServer) -> ClientConfig {
    ClientConfig::new(SID, TOKEN).api_url(server.uri()).from("+15550001111")
}

fn client(server: &MockServer) -> TwilioClient {
    TwilioClient::new(config(server)).unwrap()
}

fn created(sid: &str) -> ResponseTemplate {
    ResponseTemplate::new(201).set_body_json(json!({ "sid": sid, "status": "queued", "to": "+1", "from": "+2" }))
}

async fn form(server: &MockServer) -> Vec<(String, String)> {
    let requests = server.received_requests().await.unwrap();

    form_urlencoded(&requests[0].body)
}

fn form_urlencoded(body: &[u8]) -> Vec<(String, String)> {
    String::from_utf8_lossy(body)
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));

            (decode(key), decode(value))
        })
        .collect()
}

fn decode(value: &str) -> String {
    let bytes = value.replace('+', " ").into_bytes();
    let mut out = Vec::new();
    let mut index = 0;

    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[index + 1..index + 3]).unwrap();

            out.push(u8::from_str_radix(hex, 16).unwrap());
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }

    String::from_utf8(out).unwrap()
}

fn map(pairs: &[(String, String)]) -> HashMap<&str, &str> {
    pairs.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect()
}

#[tokio::test]
async fn sends_an_sms_with_basic_auth_to_the_messages_endpoint() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/2010-04-01/Accounts/ACtest/Messages.json"))
        .and(header("content-type", "application/x-www-form-urlencoded"))
        // base64("ACtest:secret_token_xyz")
        .and(header("authorization", "Basic QUN0ZXN0OnNlY3JldF90b2tlbl94eXo="))
        .respond_with(created("SM123"))
        .expect(1)
        .mount(&server)
        .await;

    let resource = client(&server)
        .send_sms("+15558675309", &SmsMessage::create("  Hello there  "))
        .await
        .unwrap();

    let params = form(&server).await;
    let params = map(&params);

    assert_eq!(resource.sid, "SM123");
    assert_eq!(resource.status.as_deref(), Some("queued"));
    assert_eq!(params["To"], "+15558675309");
    assert_eq!(params["From"], "+15550001111");
    assert_eq!(params["Body"], "Hello there");
    assert!(!params.contains_key("MessagingServiceSid"));
}

#[tokio::test]
async fn api_key_credentials_use_the_key_as_basic_auth_user() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/2010-04-01/Accounts/ACtest/Messages.json"))
        // base64("SKkey:keysecret")
        .and(header("authorization", "Basic U0trZXk6a2V5c2VjcmV0"))
        .respond_with(created("SM1"))
        .expect(1)
        .mount(&server)
        .await;

    let settings = ClientConfig::with_api_key(SID, "SKkey", "keysecret")
        .api_url(server.uri())
        .from("+15550001111");

    TwilioClient::new(settings)
        .unwrap()
        .send_sms("+1", &SmsMessage::create("Hi"))
        .await
        .unwrap();
}

#[tokio::test]
async fn messaging_service_sid_replaces_the_need_for_a_from_number() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .respond_with(created("SM1"))
        .mount(&server)
        .await;

    let mut settings = config(&server);
    settings.from = None;

    TwilioClient::new(settings)
        .unwrap()
        .send_sms("+1", &SmsMessage::create("Hi").messaging_service_sid("MG123"))
        .await
        .unwrap();

    let params = form(&server).await;
    let params = map(&params);

    assert_eq!(params["MessagingServiceSid"], "MG123");
    assert!(!params.contains_key("From"));
}

#[tokio::test]
async fn the_configured_service_sid_is_sent_with_the_from_number() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .respond_with(created("SM1"))
        .mount(&server)
        .await;

    let settings = config(&server).sms_service_sid("MGconfig").shorten_urls(true);

    TwilioClient::new(settings)
        .unwrap()
        .send_sms("+1", &SmsMessage::create("Hi"))
        .await
        .unwrap();

    let params = form(&server).await;
    let params = map(&params);

    assert_eq!(params["MessagingServiceSid"], "MGconfig");
    assert_eq!(params["From"], "+15550001111");
    assert_eq!(params["ShortenUrls"], "true");
}

#[tokio::test]
async fn mms_media_status_callback_and_options_are_sent() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .respond_with(created("SM1"))
        .mount(&server)
        .await;

    let message = SmsMessage::create("Look")
        .media_url("https://example.com/a.png")
        .media_url("https://example.com/b.png")
        .status_callback("https://example.com/status")
        .validity_period(600_u32)
        .max_price(0.05_f64)
        .smart_encoded(true)
        .send_at("2026-12-25T10:00:00Z")
        .schedule_type("fixed");

    client(&server).send_sms("+1", &message).await.unwrap();

    let params = form(&server).await;
    let media: Vec<&str> = params
        .iter()
        .filter(|(k, _)| k == "MediaUrl")
        .map(|(_, v)| v.as_str())
        .collect();
    let params = map(&params);

    assert_eq!(media, ["https://example.com/a.png", "https://example.com/b.png"]);
    assert_eq!(params["StatusCallback"], "https://example.com/status");
    assert_eq!(params["ValidityPeriod"], "600");
    assert_eq!(params["MaxPrice"], "0.05");
    assert_eq!(params["SmartEncoded"], "true");
    assert_eq!(params["SendAt"], "2026-12-25T10:00:00Z");
    assert_eq!(params["ScheduleType"], "fixed");
}

#[tokio::test]
async fn content_templates_send_the_sid_and_json_variables() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .respond_with(created("SM1"))
        .mount(&server)
        .await;

    let message = SmsMessage::new()
        .content_sid("HX123")
        .content_variables([("1", "John Doe"), ("2", "ACME")]);

    client(&server).send_sms("+1", &message).await.unwrap();

    let params = form(&server).await;
    let params = map(&params);
    let variables: Value = serde_json::from_str(params["ContentVariables"]).unwrap();

    assert_eq!(params["ContentSid"], "HX123");
    assert_eq!(variables, json!({ "1": "John Doe", "2": "ACME" }));
    assert!(!params.contains_key("Body"));
}

#[tokio::test]
async fn whatsapp_prefixes_the_recipient_and_the_sender_once() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .respond_with(created("SM1"))
        .mount(&server)
        .await;

    client(&server)
        .send_sms(
            "+15558675309",
            &SmsMessage::create("Hi").whatsapp().from("whatsapp:+14155238886"),
        )
        .await
        .unwrap();
    client(&server)
        .send_sms("whatsapp:+15558675309", &SmsMessage::create("Hi").whatsapp())
        .await
        .unwrap();

    let requests = server.received_requests().await.unwrap();
    let first = form_urlencoded(&requests[0].body);
    let second = form_urlencoded(&requests[1].body);

    assert_eq!(map(&first)["To"], "whatsapp:+15558675309");
    assert_eq!(map(&first)["From"], "whatsapp:+14155238886");
    assert_eq!(map(&second)["To"], "whatsapp:+15558675309");
    assert_eq!(map(&second)["From"], "whatsapp:+15550001111");
}

#[tokio::test]
async fn debug_to_replaces_the_recipient() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .respond_with(created("SM1"))
        .mount(&server)
        .await;

    TwilioClient::new(config(&server).debug_to("+19998887777"))
        .unwrap()
        .send_sms("+15558675309", &SmsMessage::create("Hi"))
        .await
        .unwrap();

    assert_eq!(map(&form(&server).await)["To"], "+19998887777");
}

#[tokio::test]
async fn the_alphanumeric_sender_applies_only_when_asked_for() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .respond_with(created("SM1"))
        .mount(&server)
        .await;

    let client = TwilioClient::new(config(&server).alphanumeric_sender("ACME")).unwrap();

    client.send_sms("+1", &SmsMessage::create("a")).await.unwrap();
    client
        .send_sms("+1", &SmsMessage::create("b").use_alphanumeric_sender())
        .await
        .unwrap();

    let requests = server.received_requests().await.unwrap();

    assert_eq!(map(&form_urlencoded(&requests[0].body))["From"], "+15550001111");
    assert_eq!(map(&form_urlencoded(&requests[1].body))["From"], "ACME");
}

#[tokio::test]
async fn places_a_call_with_a_twiml_url() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/2010-04-01/Accounts/ACtest/Calls.json"))
        .respond_with(created("CA123"))
        .expect(1)
        .mount(&server)
        .await;

    let message = CallMessage::create("https://example.com/twiml")
        .method("GET")
        .status_callback("https://example.com/status")
        .fallback_url("https://example.com/fallback");

    let resource = client(&server).make_call("+15558675309", &message).await.unwrap();

    let params = form(&server).await;
    let params = map(&params);

    assert_eq!(resource.sid, "CA123");
    assert_eq!(params["To"], "+15558675309");
    assert_eq!(params["From"], "+15550001111");
    assert_eq!(params["Url"], "https://example.com/twiml");
    assert_eq!(params["Method"], "GET");
    assert_eq!(params["StatusCallback"], "https://example.com/status");
    assert_eq!(params["FallbackUrl"], "https://example.com/fallback");
}

#[tokio::test]
async fn a_say_call_sends_escaped_inline_twiml() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .respond_with(created("CA1"))
        .mount(&server)
        .await;

    client(&server)
        .send("+1", CallMessage::say("Tom & <Jerry>"))
        .await
        .unwrap();

    let params = form(&server).await;
    let params = map(&params);

    assert_eq!(
        params["Twiml"],
        "<Response><Say>Tom &amp; &lt;Jerry&gt;</Say></Response>"
    );
    assert!(!params.contains_key("Url"));
}

#[tokio::test]
async fn a_call_needs_a_from_number() {
    let server = MockServer::start().await;
    let mut settings = config(&server);
    settings.from = None;

    let error = TwilioClient::new(settings)
        .unwrap()
        .make_call("+1", &CallMessage::create("https://example.com/t"))
        .await
        .unwrap_err();

    assert!(matches!(error, Error::Channel(ChannelError::MissingFrom)));
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn local_errors_never_reach_twilio() {
    let server = MockServer::start().await;
    let mut no_from = config(&server);
    no_from.from = None;

    let mut no_credentials = config(&server);
    no_credentials.auth_token = None;

    let missing_from = TwilioClient::new(no_from)
        .unwrap()
        .send_sms("+1", &SmsMessage::create("Hi"))
        .await
        .unwrap_err();
    let missing_credentials = TwilioClient::new(no_credentials)
        .unwrap()
        .send_sms("+1", &SmsMessage::create("Hi"))
        .await
        .unwrap_err();
    let empty = client(&server).send_sms("+1", &SmsMessage::new()).await.unwrap_err();
    let no_receiver = client(&server)
        .send_sms("  ", &SmsMessage::create("Hi"))
        .await
        .unwrap_err();

    assert!(matches!(missing_from, Error::Channel(ChannelError::MissingFrom)));
    assert!(matches!(
        missing_credentials,
        Error::Channel(ChannelError::MissingCredentials)
    ));
    assert!(matches!(empty, Error::Channel(ChannelError::InvalidMessage(_))));
    assert!(matches!(no_receiver, Error::Channel(ChannelError::InvalidReceiver)));
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn twilio_errors_are_typed() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(400).set_body_json(json!({
            "code": 21211,
            "message": "The 'To' number is not a valid phone number.",
            "more_info": "https://www.twilio.com/docs/errors/21211",
            "status": 400,
        })))
        .mount(&server)
        .await;

    let error = client(&server)
        .send_sms("+1", &SmsMessage::create("Hi"))
        .await
        .unwrap_err();

    assert_eq!(error.twilio_error_code(), Some(21211));
    assert_eq!(
        error.to_string(),
        "Twilio API Error [21211]: The 'To' number is not a valid phone number."
    );

    let Error::Api(api) = error else {
        panic!("expected an API error")
    };

    assert_eq!(api.status(), 400);
    assert_eq!(api.more_info(), Some("https://www.twilio.com/docs/errors/21211"));
    assert!(!api.is_unauthorized());
}

#[tokio::test]
async fn an_unreadable_error_body_falls_back_to_the_http_status() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(503).set_body_string("<html>down</html>"))
        .mount(&server)
        .await;

    let error = client(&server)
        .send_sms("+1", &SmsMessage::create("Hi"))
        .await
        .unwrap_err();

    assert_eq!(error.twilio_error_code(), Some(503));
}

#[tokio::test]
async fn fetch_account_verifies_the_credentials() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/2010-04-01/Accounts/ACtest.json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "sid": "ACtest", "friendly_name": "Acme", "status": "active",
        })))
        .mount(&server)
        .await;

    let account = client(&server).fetch_account().await.unwrap();

    assert_eq!(account.friendly_name.as_deref(), Some("Acme"));
    assert_eq!(account.status.as_deref(), Some("active"));
}

#[tokio::test]
async fn a_transport_error_and_debug_output_never_contain_the_secret() {
    let settings = ClientConfig::new(SID, TOKEN).api_url("http://127.0.0.1:1").from("+1");
    let client = TwilioClient::new(settings).unwrap();

    let error = client.send_sms("+1", &SmsMessage::create("Hi")).await.unwrap_err();

    assert!(matches!(error, Error::Http(_)));
    assert!(!format!("{error:?}").contains(TOKEN));
    assert!(!error.to_string().contains(TOKEN));
    assert!(!format!("{client:?}").contains(TOKEN));
    assert!(!format!("{:?}", ClientConfig::with_api_key(SID, "SKkey", "hidden_secret")).contains("hidden_secret"));
}

#[test]
fn ignored_error_codes_default_and_parse() {
    let defaults = ClientConfig::default();

    assert!(defaults.is_ignored_error_code(21608));
    assert!(defaults.is_ignored_error_code(21211));
    assert!(!defaults.is_ignored_error_code(30008));

    let custom = ClientConfig::default().ignored_error_codes("30008, nope");

    assert!(custom.is_ignored_error_code(30008));
    assert!(!custom.is_ignored_error_code(21608));
    assert!(
        ClientConfig::default()
            .ignored_error_codes("*")
            .is_ignored_error_code(1)
    );
}

#[test]
fn messages_round_trip_through_serde() {
    let message: TwilioMessage = SmsMessage::create("Hi")
        .media_url("https://example.com/a.png")
        .whatsapp()
        .into();
    let json = serde_json::to_string(&message).unwrap();

    assert_eq!(serde_json::from_str::<TwilioMessage>(&json).unwrap(), message);
    assert_eq!(TwilioMessage::from("Hello"), TwilioMessage::sms("Hello"));
}

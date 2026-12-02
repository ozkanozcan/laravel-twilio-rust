# laravel-twilio

> Part of **OzSuite**, open-source packages for Laravel Rust by Özkan Özcan. See [all OzSuite packages](#ozsuite-packages).

Twilio notifications for [Laravel Rust](https://laravel.com/rust): SMS, MMS, WhatsApp and voice calls, with a
standalone REST client you can use without the framework. It is the Rust counterpart of the PHP package
[`laravel-notification-channels/twilio`](https://github.com/laravel-notification-channels/twilio).

> **Beta notice.** Laravel Rust (`laravel-rust` 0.1.x) is in beta and its API may change before 1.0. All framework
> code in this crate lives in the `integration` module behind the `laravel` feature, so a framework change only
> touches that layer. The core client and message builders do not depend on the framework.

## Installation

```shell
cargo add laravel-twilio
```

Use only the client, without Laravel Rust:

```shell
cargo add laravel-twilio --no-default-features
```

## Register the provider

Laravel Rust has no package auto-discovery. Add the provider in `src/app.rs`:

```rust
use laravel::Application;
use laravel_twilio::TwilioServiceProvider;

Application::configure().with_providers(|providers| {
    providers.add(TwilioServiceProvider);
})
```

The provider registers the `twilio` config section, a `TwilioClient` singleton in the container, the `twilio`
notification channel and the `twilio:test` command.

## Configuration

Settings are read from the environment, with the same variable names as the PHP package. Put them in `.env`:

| Variable | Default | Meaning |
| --- | --- | --- |
| `TWILIO_ACCOUNT_SID` | empty | Account SID, always required. |
| `TWILIO_AUTH_TOKEN` | none | Auth token (not needed with an API key). |
| `TWILIO_USERNAME` | none | API key SID (alternative to the auth token). |
| `TWILIO_PASSWORD` | none | API key secret. |
| `TWILIO_FROM` | none | Default sender number. |
| `TWILIO_ALPHA_SENDER` | none | Alphanumeric sender id, used by messages that call `use_alphanumeric_sender()`. |
| `TWILIO_SMS_SERVICE_SID` | none | Default Messaging Service SID (recommended by Twilio). |
| `TWILIO_SHORTEN_URLS` | `false` | Enable Twilio's URL shortener. |
| `TWILIO_DEBUG_TO` | none | Route every message and call to this number (development). |
| `TWILIO_ENABLED` | `true` | `false` turns the channel into a no-op. |
| `TWILIO_IGNORED_ERROR_CODES` | `21608,21211,21614,21408` | Twilio error codes the channel swallows; `*` swallows all. |
| `TWILIO_API_URL` | `https://api.twilio.com` | API base URL, for proxies and tests. |
| `TWILIO_TIMEOUT` | `30` | Request timeout in seconds. |
| `TWILIO_CONNECT_TIMEOUT` | `10` | Connect timeout in seconds. |

Authentication is HTTP basic auth: the Account SID with the auth token, or the API key SID with its secret (the API
key wins when both are set). To change one field in code, use `config.section_mut::<TwilioConfig>()` in
`with_config`. The auth token and API key secret are never logged and are redacted from `Debug` output.

## Sending a notification

Build a `TwilioMessage` with a `#[via(Twilio)]` method, and implement `Receives<Twilio>` on the notifiable to return
the phone number in E.164 form:

```rust
use laravel::notification;
use laravel::notification::Receives;
use laravel_twilio::{CallMessage, SmsMessage, Twilio, TwilioMessage};

impl Receives<Twilio> for User {
    fn route(&self) -> Option<String> {
        self.phone_number.clone()
    }
}

pub struct AccountApproved;

#[notification]
impl AccountApproved {
    #[via(Twilio)]
    fn twilio(&self, user: &User) -> TwilioMessage {
        SmsMessage::create(format!("Your {} account was approved!", user.service)).into()
    }
}

notification::to(&user).queue(AccountApproved).await?;
```

`route` returning `None` skips Twilio for that notifiable. More message kinds:

```rust
// MMS
SmsMessage::create("Look at this").media_url("https://picsum.photos/300");

// WhatsApp: the recipient and sender get the `whatsapp:` prefix automatically
SmsMessage::create("Hello").whatsapp().from("+14155238886");

// Content template
SmsMessage::new().content_sid("HXXXXXXXX").content_variables([("1", "John Doe"), ("2", "ACME")]);

// Messaging Service instead of a from number, with a status callback
SmsMessage::create("Hi").messaging_service_sid("MGXXXXXXXX").status_callback("https://example.com/status");

// Voice call: TwiML URL, or read a text aloud
CallMessage::create("https://example.com/your-twiml-url");
CallMessage::say("Your account was approved");
```

A complete example is in [`examples/notification.rs`](examples/notification.rs).

## Using the client directly

The client is a container singleton: `laravel::resolve::<TwilioClient>().await?` or `Inject<TwilioClient>`. Without
the framework, build it yourself:

```rust
use laravel_twilio::{CallMessage, ClientConfig, SmsMessage, TwilioClient};

let client = TwilioClient::new(ClientConfig::new("ACxxxxxxxx", "auth_token").from("+15550001111"))?;

let sent = client.send_sms("+15558675309", &SmsMessage::create("Hello")).await?;
println!("{} {:?}", sent.sid, sent.status);

client.make_call("+15558675309", &CallMessage::say("Hello")).await?;

// API key authentication
let client = TwilioClient::new(ClientConfig::with_api_key("ACxxxxxxxx", "SKxxxxxxxx", "secret"))?;
```

Errors are typed: `Error::Api(ApiError)` with `code()` (the Twilio error code), `message()`, `status()` and
`more_info()`; `Error::Channel(ChannelError)` for missing credentials, sender, recipient or content before anything is
sent; `Error::Http` for transport failures.

## Message reference

`SmsMessage` (PHP `TwilioSmsMessage`, `TwilioMmsMessage`, `TwilioContentTemplateMessage`):

| Method | Twilio parameter |
| --- | --- |
| `create(body)` / `content(body)` | `Body` |
| `from(..)` / `sender(..)` | `From` |
| `messaging_service_sid(..)` | `MessagingServiceSid` |
| `media_url(..)` (repeatable) | `MediaUrl` |
| `content_sid(..)`, `content_variables([..])` | `ContentSid`, `ContentVariables` |
| `status_callback(..)`, `application_sid(..)` | `StatusCallback`, `ApplicationSid` |
| `force_delivery`, `max_price`, `provide_feedback`, `validity_period`, `attempt` | same names |
| `content_retention`, `address_retention`, `smart_encoded`, `persistent_action` | same names |
| `schedule_type`, `send_at`, `send_as_mms`, `risk_check` | same names |
| `whatsapp()` | adds `whatsapp:` to `To` and `From` |
| `use_alphanumeric_sender()` | uses `TWILIO_ALPHA_SENDER` as `From` |

`CallMessage` (PHP `TwilioCallMessage`): `create(url)` / `url(..)`, `twiml(..)`, `say(text)`, `from(..)`,
`method(..)`, `status_callback(..)`, `status_callback_method(..)`, `fallback_url(..)`, `fallback_method(..)`,
`application_sid(..)`.

Messages are `Serialize + Deserialize`, so queued notifications carry them. The channel rejects a text without
content (or over 1,600 characters) and a call without TwiML when the notification is built.

## The `twilio:test` command

```shell
laravel twilio:test
laravel twilio:test --to=+15558675309 --message="Hello"
laravel twilio:test --to=+15558675309 --whatsapp
laravel twilio:test --to=+15558675309 --call
```

It fetches the account to verify the credentials, prints its SID, name and status, then sends a test message (or
call) to `--to` or `TWILIO_DEBUG_TO`.

## Feature flags

| Feature | Default | Enables |
| --- | --- | --- |
| `laravel` | yes | `TwilioConfig`, `TwilioServiceProvider`, the `Twilio` channel and `twilio:test`. Depends on `laravel-rust` with default features off. |

With `--no-default-features` you get `TwilioClient`, the message builders and the error types only. The HTTP stack
(`reqwest` 0.13 with rustls and the `ring` provider) matches `laravel-rust`, so applications compile one copy.

## Testing

```shell
cargo test
cargo test --no-default-features
```

Tests use a local mock server and never call Twilio. Point `TWILIO_API_URL` at your own mock in application tests, or
use `notification::fake()` and `sent.message::<Twilio>()` to assert on notifications.

## OzSuite packages

OzSuite is a family of open-source packages for Laravel Rust, maintained by Özkan Özcan.

| Crate | What it does |
|---|---|
| [laravel-telegram](https://crates.io/crates/laravel-telegram) | Telegram Bot notification channel |
| [laravel-whatsapp](https://crates.io/crates/laravel-whatsapp) | WhatsApp Business Cloud API notification channel |
| **laravel-twilio** | Twilio SMS, MMS, WhatsApp and voice notifications |
| [laravel-netgsm](https://crates.io/crates/laravel-netgsm) | NetGSM SMS notifications (Turkey) |
| [laravel-iletimerkezi](https://crates.io/crates/laravel-iletimerkezi) | İleti Merkezi SMS notifications (Turkey) |
| [laravel-qrcode](https://crates.io/crates/laravel-qrcode) | QR codes as SVG or PNG |
| [laravel-barcode](https://crates.io/crates/laravel-barcode) | 1D barcodes: Code 128, EAN, UPC and more |
| [laravel-sqids](https://crates.io/crates/laravel-sqids) | Short, unique ids with Sqids |
| [laravel-hashids](https://crates.io/crates/laravel-hashids) | Hashids, compatible with PHP vinkla/hashids |
| [laravel-captcha](https://crates.io/crates/laravel-captcha) | reCAPTCHA, Cloudflare Turnstile and hCaptcha |
| [laravel-geoip](https://crates.io/crates/laravel-geoip) | IP geolocation with MaxMind, ipinfo and ip-api |
| [laravel-breadcrumbs](https://crates.io/crates/laravel-breadcrumbs) | Breadcrumbs with HTML and JSON-LD output |
| [laravel-slug](https://crates.io/crates/laravel-slug) | URL slugs for models, Turkish-aware |

## License

MIT. See [LICENSE](LICENSE).

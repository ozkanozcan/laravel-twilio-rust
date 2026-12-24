# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows
[Semantic Versioning](https://semver.org/) (0.x releases may change the API between minor versions).

## [0.1.5] - 2026-12-25

### Changed

- Accept Laravel Rust 0.5 as well as 0.1 to 0.4 (`laravel-rust = ">=0.1, <0.6"`). No code changes; the package builds
  and its tests pass on 0.5.

## [0.1.4] - 2026-12-18

### Changed

- The `laravel` feature now accepts Laravel Rust 0.4 as well as 0.1, 0.2 and 0.3 (`laravel-rust = ">=0.1, <0.5"`). No
  code changes; the package builds and its tests pass on 0.4.

## [0.1.3] - 2026-12-09

### Changed

- The `laravel` feature now accepts Laravel Rust 0.3 as well as 0.1 and 0.2 (`laravel-rust = ">=0.1, <0.4"`). No
  code changes; the package builds and its tests pass on 0.3.

## [0.1.2] - 2026-12-05

### Changed

- The `laravel` feature now accepts Laravel Rust 0.2 as well as 0.1 (`laravel-rust = ">=0.1, <0.3"`). No code
  changes; the package builds and its tests pass on both lines.

## [0.1.1] - 2026-12-02

### Changed

- README states that this is a community package, not an official Laravel package, and links to the full list of OzSuite packages.

## [0.1.0] - 2026-12-02

First release, a Rust counterpart of the PHP package `laravel-notification-channels/twilio`.

### Added

- `SmsMessage` builder: SMS, MMS (`media_url`), WhatsApp (`whatsapp()`), content templates (`content_sid`,
  `content_variables`), Messaging Service SID, status callback, scheduling and the other optional Create Message
  parameters.
- `CallMessage` builder: TwiML URL, inline TwiML, `say(text)`, methods, status callback and fallback URL.
- `TwilioClient` async client: `send_sms`, `make_call`, `send` and `fetch_account`, with Account SID plus auth token or
  API key authentication, `TWILIO_DEBUG_TO` routing, configurable API base URL and timeouts.
- Typed errors: `ApiError` (Twilio error code, message, HTTP status, `more_info`) and `ChannelError`.
- `laravel` feature (default): `TwilioConfig` section with the same `TWILIO_*` variables as the PHP package,
  `TwilioServiceProvider` (client singleton in the container), the `twilio` notification channel (honours
  `TWILIO_ENABLED` and `TWILIO_IGNORED_ERROR_CODES`) and the `twilio:test` command.

### Changed compared with the PHP package

- One `SmsMessage` type covers `TwilioSmsMessage`, `TwilioMmsMessage` and `TwilioContentTemplateMessage`; several media
  URLs are allowed.
- `TwilioMessage` is an enum of `SmsMessage` and `CallMessage` because a channel has one message type.
- `whatsapp()` adds the `whatsapp:` prefix to the recipient and sender automatically.
- `CallMessage::say` and inline TwiML are new; the PHP package only supports a TwiML URL.
- `StatusCallbackMethod` is sent for calls only; the Messages resource has no such parameter. The call `Status`
  option is dropped because it is not a Create Call parameter.
- The recipient comes from `Receives<Twilio>`, not the `phone_number` attribute. The PHP `canReceiveAlphanumericSender`
  notifiable method becomes `SmsMessage::use_alphanumeric_sender()`.
- `TWILIO_IGNORED_ERROR_CODES` is a comma separated environment variable (the PHP package uses a config array).
- The channel refuses a message without content before sending. There is no `NotificationFailed` event; swallowed
  errors are logged at debug level.
- The auth token and API key secret never appear in `Debug` output, errors or logs.

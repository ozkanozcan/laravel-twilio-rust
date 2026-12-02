use std::fmt;

use ::laravel::config::Section;
use ::laravel::time::ExactDuration;

use crate::config::ClientConfig;

/// The `twilio` configuration section, read from the environment
/// (`config/twilio-notification-channel.php`).
///
/// Override single fields in `src/app.rs` with
/// `config.section_mut::<TwilioConfig>().shorten_urls = true`.
#[derive(Clone, Section)]
pub struct TwilioConfig {
    /// Send notifications at all.
    #[env("TWILIO_ENABLED", default = true)]
    pub enabled: bool,
    /// Account SID, always required.
    #[env("TWILIO_ACCOUNT_SID", default = "")]
    pub account_sid: String,
    /// Auth token, optional when using an API key.
    #[env("TWILIO_AUTH_TOKEN")]
    pub auth_token: Option<String>,
    /// API key SID, optional when using the auth token.
    #[env("TWILIO_USERNAME")]
    pub username: Option<String>,
    /// API key secret, optional when using the auth token.
    #[env("TWILIO_PASSWORD")]
    pub password: Option<String>,
    /// Default sender number.
    #[env("TWILIO_FROM")]
    pub from: Option<String>,
    /// Alphanumeric sender id.
    #[env("TWILIO_ALPHA_SENDER")]
    pub alphanumeric_sender: Option<String>,
    /// Default Messaging Service SID (recommended by Twilio).
    #[env("TWILIO_SMS_SERVICE_SID")]
    pub sms_service_sid: Option<String>,
    /// Enable Twilio's URL shortener.
    #[env("TWILIO_SHORTEN_URLS", default = false)]
    pub shorten_urls: bool,
    /// Route every message and call to this number, for development.
    #[env("TWILIO_DEBUG_TO")]
    pub debug_to: Option<String>,
    /// Comma separated Twilio error codes the channel swallows, or `*` for all.
    #[env("TWILIO_IGNORED_ERROR_CODES", default = "21608,21211,21614,21408")]
    pub ignored_error_codes: String,
    /// API base URL, for proxies and tests.
    #[env("TWILIO_API_URL", default = "https://api.twilio.com")]
    pub api_url: String,
    /// Request timeout.
    #[env("TWILIO_TIMEOUT", seconds, default = 30)]
    pub timeout: ExactDuration,
    /// Connect timeout.
    #[env("TWILIO_CONNECT_TIMEOUT", seconds, default = 10)]
    pub connect_timeout: ExactDuration,
}

impl fmt::Debug for TwilioConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TwilioConfig")
            .field("enabled", &self.enabled)
            .field("account_sid", &self.account_sid)
            .field("auth_token", &self.auth_token.as_ref().map(|_| "<redacted>"))
            .field("username", &self.username)
            .field("password", &self.password.as_ref().map(|_| "<redacted>"))
            .field("from", &self.from)
            .field("api_url", &self.api_url)
            .finish_non_exhaustive()
    }
}

impl TwilioConfig {
    /// The framework-independent client settings for this section.
    #[must_use]
    pub fn client_config(&self) -> ClientConfig {
        let filled = |value: &Option<String>| value.clone().filter(|value| !value.trim().is_empty());

        ClientConfig {
            enabled: self.enabled,
            account_sid: self.account_sid.trim().to_owned(),
            auth_token: filled(&self.auth_token),
            username: filled(&self.username),
            password: filled(&self.password),
            from: filled(&self.from),
            alphanumeric_sender: filled(&self.alphanumeric_sender),
            sms_service_sid: filled(&self.sms_service_sid),
            shorten_urls: self.shorten_urls,
            debug_to: filled(&self.debug_to),
            api_url: self.api_url.clone(),
            timeout: self.timeout.into(),
            connect_timeout: self.connect_timeout.into(),
            ..ClientConfig::default()
        }
        .ignored_error_codes(&self.ignored_error_codes)
    }
}

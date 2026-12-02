//! Settings of a [`TwilioClient`](crate::TwilioClient); the equivalent of `config/twilio-notification-channel.php`.

use std::fmt;
use std::time::Duration;

/// The public Twilio REST API base URL.
pub const DEFAULT_API_URL: &str = "https://api.twilio.com";

/// The PHP package's default `ignored_error_codes`, as a comma separated list.
///
/// 21608: the `To` number is not verified for this account. 21211: invalid `To` number.
/// 21614: `To` is not a valid mobile number. 21408: sending to the region is not enabled.
pub const DEFAULT_IGNORED_ERROR_CODES: &str = "21608,21211,21614,21408";

/// Client settings.
///
/// Authentication works two ways, like the PHP package: Account SID plus auth token, or an API
/// key (`username` is the key SID, `password` the key secret) together with the Account SID. The
/// API key wins when both are set.
#[derive(Clone)]
pub struct ClientConfig {
    /// Send notifications at all (`TWILIO_ENABLED`).
    pub enabled: bool,
    /// Account SID, always required (`TWILIO_ACCOUNT_SID`).
    pub account_sid: String,
    /// Auth token (`TWILIO_AUTH_TOKEN`).
    pub auth_token: Option<String>,
    /// API key SID (`TWILIO_USERNAME`).
    pub username: Option<String>,
    /// API key secret (`TWILIO_PASSWORD`).
    pub password: Option<String>,
    /// Default sender number (`TWILIO_FROM`).
    pub from: Option<String>,
    /// Alphanumeric sender id, used by messages that ask for it (`TWILIO_ALPHA_SENDER`).
    pub alphanumeric_sender: Option<String>,
    /// Default Messaging Service SID (`TWILIO_SMS_SERVICE_SID`).
    pub sms_service_sid: Option<String>,
    /// Turn on Twilio's URL shortener (`TWILIO_SHORTEN_URLS`).
    pub shorten_urls: bool,
    /// Route every message and call to this number, for development (`TWILIO_DEBUG_TO`).
    pub debug_to: Option<String>,
    /// Twilio error codes the channel swallows (`TWILIO_IGNORED_ERROR_CODES`).
    pub ignored_error_codes: Vec<i64>,
    /// Swallow every Twilio error (`*` in `TWILIO_IGNORED_ERROR_CODES`).
    pub ignore_all_errors: bool,
    /// API base URL, overridable for proxies and tests (`TWILIO_API_URL`).
    pub api_url: String,
    /// Total request timeout (`TWILIO_TIMEOUT`).
    pub timeout: Duration,
    /// Connect timeout (`TWILIO_CONNECT_TIMEOUT`).
    pub connect_timeout: Duration,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            account_sid: String::new(),
            auth_token: None,
            username: None,
            password: None,
            from: None,
            alphanumeric_sender: None,
            sms_service_sid: None,
            shorten_urls: false,
            debug_to: None,
            ignored_error_codes: parse_error_codes(DEFAULT_IGNORED_ERROR_CODES).0,
            ignore_all_errors: false,
            api_url: DEFAULT_API_URL.to_owned(),
            timeout: Duration::from_secs(30),
            connect_timeout: Duration::from_secs(10),
        }
    }
}

impl fmt::Debug for ClientConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let secret = |value: &Option<String>| value.as_ref().map(|_| "<redacted>");

        f.debug_struct("ClientConfig")
            .field("enabled", &self.enabled)
            .field("account_sid", &self.account_sid)
            .field("auth_token", &secret(&self.auth_token))
            .field("username", &self.username)
            .field("password", &secret(&self.password))
            .field("from", &self.from)
            .field("alphanumeric_sender", &self.alphanumeric_sender)
            .field("sms_service_sid", &self.sms_service_sid)
            .field("shorten_urls", &self.shorten_urls)
            .field("debug_to", &self.debug_to)
            .field("ignored_error_codes", &self.ignored_error_codes)
            .field("ignore_all_errors", &self.ignore_all_errors)
            .field("api_url", &self.api_url)
            .field("timeout", &self.timeout)
            .field("connect_timeout", &self.connect_timeout)
            .finish()
    }
}

impl ClientConfig {
    /// Settings for Account SID plus auth token authentication, with the PHP package's defaults.
    #[must_use]
    pub fn new(account_sid: impl Into<String>, auth_token: impl Into<String>) -> Self {
        Self {
            account_sid: account_sid.into(),
            auth_token: Some(auth_token.into()),
            ..Self::default()
        }
    }

    /// Settings for API key authentication: the Account SID, the key SID and the key secret.
    #[must_use]
    pub fn with_api_key(
        account_sid: impl Into<String>,
        key_sid: impl Into<String>,
        key_secret: impl Into<String>,
    ) -> Self {
        Self {
            account_sid: account_sid.into(),
            username: Some(key_sid.into()),
            password: Some(key_secret.into()),
            ..Self::default()
        }
    }

    /// Set the default sender number.
    #[must_use]
    pub fn from(mut self, from: impl Into<String>) -> Self {
        self.from = Some(from.into());
        self
    }

    /// Set the default Messaging Service SID.
    #[must_use]
    pub fn sms_service_sid(mut self, sid: impl Into<String>) -> Self {
        self.sms_service_sid = Some(sid.into());
        self
    }

    /// Set the alphanumeric sender id.
    #[must_use]
    pub fn alphanumeric_sender(mut self, sender: impl Into<String>) -> Self {
        self.alphanumeric_sender = Some(sender.into());
        self
    }

    /// Route everything to one number, for development.
    #[must_use]
    pub fn debug_to(mut self, number: impl Into<String>) -> Self {
        self.debug_to = Some(number.into());
        self
    }

    /// Turn Twilio's URL shortener on or off.
    #[must_use]
    pub fn shorten_urls(mut self, enabled: bool) -> Self {
        self.shorten_urls = enabled;
        self
    }

    /// Set the API base URL.
    #[must_use]
    pub fn api_url(mut self, url: impl Into<String>) -> Self {
        self.api_url = url.into();
        self
    }

    /// Set the total and connect timeouts.
    #[must_use]
    pub fn timeouts(mut self, timeout: Duration, connect_timeout: Duration) -> Self {
        self.timeout = timeout;
        self.connect_timeout = connect_timeout;
        self
    }

    /// Set the swallowed error codes from a comma separated list such as `21608,21211`, or `*`
    /// for all of them. Unparsable entries are ignored.
    #[must_use]
    pub fn ignored_error_codes(mut self, list: &str) -> Self {
        let (codes, all) = parse_error_codes(list);

        self.ignored_error_codes = codes;
        self.ignore_all_errors = all;
        self
    }

    /// Whether the channel swallows this Twilio error code.
    #[must_use]
    pub fn is_ignored_error_code(&self, code: i64) -> bool {
        self.ignore_all_errors || self.ignored_error_codes.contains(&code)
    }

    /// The `(user, password)` pair for HTTP basic auth, or `None` when nothing is configured.
    pub(crate) fn credentials(&self) -> Option<(&str, &str)> {
        if self.account_sid.is_empty() {
            return None;
        }

        if let (Some(user), Some(password)) = (set(self.username.as_deref()), set(self.password.as_deref())) {
            return Some((user, password));
        }

        set(self.auth_token.as_deref()).map(|token| (self.account_sid.as_str(), token))
    }
}

fn parse_error_codes(list: &str) -> (Vec<i64>, bool) {
    let mut codes = Vec::new();
    let mut all = false;

    for entry in list.split(',').map(str::trim).filter(|entry| !entry.is_empty()) {
        if entry == "*" {
            all = true;
        } else if let Ok(code) = entry.parse::<i64>() {
            codes.push(code);
        }
    }

    (codes, all)
}

fn set(value: Option<&str>) -> Option<&str> {
    value.filter(|value| !value.is_empty())
}

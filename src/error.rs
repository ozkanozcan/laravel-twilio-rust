//! Typed errors, mirroring the PHP package's `CouldNotSendNotification` and `InvalidConfigException`.

/// Result type used across the crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Everything that can go wrong while talking to Twilio.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Twilio answered with a non-2xx status.
    #[error(transparent)]
    Api(#[from] ApiError),
    /// The channel or client is not configured correctly, or the message cannot be sent.
    #[error(transparent)]
    Channel(#[from] ChannelError),
    /// The request never produced a Twilio answer (connection, timeout, TLS, unreadable body).
    ///
    /// The request URL is stripped from the error.
    #[error("Twilio request failed: {0}")]
    Http(#[source] reqwest::Error),
    /// The HTTP client could not be built, for example because of an invalid proxy URL.
    #[error("Invalid Twilio client configuration: {0}")]
    Config(String),
}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        Self::Http(error.without_url())
    }
}

impl Error {
    /// The Twilio error code when this is an [`ApiError`].
    #[must_use]
    pub fn twilio_error_code(&self) -> Option<i64> {
        match self {
            Self::Api(error) => Some(error.code()),
            _ => None,
        }
    }
}

/// An error answered by the Twilio REST API.
///
/// `code` is Twilio's error code (see <https://www.twilio.com/docs/api/errors>), or the HTTP status
/// when the body carried none.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("Twilio API Error [{code}]: {message}")]
pub struct ApiError {
    code: i64,
    message: String,
    status: u16,
    more_info: Option<String>,
}

impl ApiError {
    /// Create an API error.
    #[must_use]
    pub fn new(message: impl Into<String>, code: i64, status: u16) -> Self {
        Self {
            code,
            message: message.into(),
            status,
            more_info: None,
        }
    }

    /// Attach the `more_info` documentation link Twilio sent.
    #[must_use]
    pub fn with_more_info(mut self, url: impl Into<String>) -> Self {
        self.more_info = Some(url.into());
        self
    }

    /// The Twilio error code.
    #[must_use]
    pub fn code(&self) -> i64 {
        self.code
    }

    /// The Twilio error message.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// The HTTP status of the answer.
    #[must_use]
    pub fn status(&self) -> u16 {
        self.status
    }

    /// The documentation link for the error code, when Twilio sent one.
    #[must_use]
    pub fn more_info(&self) -> Option<&str> {
        self.more_info.as_deref()
    }

    /// HTTP 401: the account SID, auth token or API key is wrong.
    #[must_use]
    pub fn is_unauthorized(&self) -> bool {
        self.status == 401
    }

    /// HTTP 429: too many requests.
    #[must_use]
    pub fn is_rate_limit(&self) -> bool {
        self.status == 429
    }
}

/// A configuration or message error raised before Twilio is called (`CouldNotSendNotification`).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ChannelError {
    /// Neither a message `from` number nor a messaging service SID is available.
    #[error("Notification was not sent. Missing `from` number.")]
    MissingFrom,
    /// The recipient number is empty.
    #[error("The notifiable did not have a receiving phone number. Implement Receives<Twilio> on your notifiable.")]
    InvalidReceiver,
    /// The account SID or the credentials are not configured.
    #[error(
        "Missing config. You must set either the username & password or SID and auth token (TWILIO_ACCOUNT_SID, TWILIO_AUTH_TOKEN)."
    )]
    MissingCredentials,
    /// The message has nothing to send.
    #[error("Notification was not sent. {0}")]
    InvalidMessage(String),
}

//! The Twilio REST client (`TwilioClient`), the counterpart of the PHP package's `Twilio` class.

use std::fmt;
use std::sync::Once;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::config::ClientConfig;
use crate::error::{ApiError, ChannelError, Error, Result};
use crate::message::{CallMessage, SmsMessage, TwilioMessage};

const API_VERSION: &str = "2010-04-01";
const WHATSAPP_PREFIX: &str = "whatsapp:";

/// The JSON Twilio returns for a created Message, a created Call or an Account.
///
/// Only the fields the crate itself uses are typed; everything else is in [`extra`](Self::extra).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Resource {
    /// The resource SID (`SM...` message, `CA...` call, `AC...` account).
    #[serde(default)]
    pub sid: String,
    /// Delivery or account status, such as `queued`, `ringing` or `active`.
    #[serde(default)]
    pub status: Option<String>,
    /// Recipient of a message or call.
    #[serde(default)]
    pub to: Option<String>,
    /// Sender of a message or call.
    #[serde(default)]
    pub from: Option<String>,
    /// Account name, on the Account resource.
    #[serde(default)]
    pub friendly_name: Option<String>,
    /// Twilio error code of a failed message.
    #[serde(default)]
    pub error_code: Option<i64>,
    /// Twilio error message of a failed message.
    #[serde(default)]
    pub error_message: Option<String>,
    /// Every other field Twilio returned.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// An async client for the Twilio Messages and Calls REST resources.
///
/// Cloning is cheap and shares the connection pool.
#[derive(Clone)]
pub struct TwilioClient {
    config: ClientConfig,
    client: reqwest::Client,
}

impl fmt::Debug for TwilioClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TwilioClient")
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

impl TwilioClient {
    /// Build a client from the given settings.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Config`] when the HTTP client cannot be built.
    pub fn new(mut config: ClientConfig) -> Result<Self> {
        install_tls_provider();

        config.api_url = config.api_url.trim_end_matches('/').to_owned();

        let client = reqwest::Client::builder()
            .timeout(config.timeout)
            .connect_timeout(config.connect_timeout)
            .build()
            .map_err(|error| Error::Config(error.without_url().to_string()))?;

        Ok(Self { config, client })
    }

    /// The settings this client was built with.
    #[must_use]
    pub fn config(&self) -> &ClientConfig {
        &self.config
    }

    /// Send a text message or place a call, like the PHP `Twilio::sendMessage`.
    ///
    /// # Errors
    ///
    /// See [`send_sms`](Self::send_sms) and [`make_call`](Self::make_call).
    pub async fn send(&self, to: &str, message: impl Into<TwilioMessage>) -> Result<Resource> {
        match message.into() {
            TwilioMessage::Sms(message) => self.send_sms(to, &message).await,
            TwilioMessage::Call(message) => self.make_call(to, &message).await,
        }
    }

    /// Send an SMS, MMS, WhatsApp or content template message
    /// (`POST /2010-04-01/Accounts/{AccountSid}/Messages.json`).
    ///
    /// `TWILIO_DEBUG_TO` replaces the recipient. The sender is the message's `from`, else the
    /// configured `TWILIO_FROM`; the configured Messaging Service SID is sent as well.
    ///
    /// # Errors
    ///
    /// [`ChannelError`] for missing credentials, recipient, sender or content before anything is
    /// sent, [`Error::Api`] when Twilio refuses the message, [`Error::Http`] when it cannot be
    /// reached.
    pub async fn send_sms(&self, to: &str, message: &SmsMessage) -> Result<Resource> {
        let params = self.sms_params(to, message)?;

        self.post("Messages.json", &params).await
    }

    /// Place a voice call (`POST /2010-04-01/Accounts/{AccountSid}/Calls.json`).
    ///
    /// # Errors
    ///
    /// See [`send_sms`](Self::send_sms).
    pub async fn make_call(&self, to: &str, message: &CallMessage) -> Result<Resource> {
        let params = self.call_params(to, message)?;

        self.post("Calls.json", &params).await
    }

    /// Fetch the account (`GET /2010-04-01/Accounts/{AccountSid}.json`), a cheap way to verify the
    /// credentials. Used by `twilio:test`.
    ///
    /// # Errors
    ///
    /// [`ChannelError::MissingCredentials`], [`Error::Api`] (HTTP 401 for wrong credentials),
    /// [`Error::Http`].
    pub async fn fetch_account(&self) -> Result<Resource> {
        let (user, password) = self.credentials()?;
        let url = format!(
            "{}/{API_VERSION}/Accounts/{}.json",
            self.config.api_url, self.config.account_sid
        );
        let response = self.client.get(url).basic_auth(user, Some(password)).send().await?;

        parse(response).await
    }

    /// The form parameters of a Create Message request.
    pub(crate) fn sms_params(&self, to: &str, message: &SmsMessage) -> Result<Vec<(String, String)>> {
        self.credentials()?;

        if let Some(problem) = message.problem() {
            return Err(ChannelError::InvalidMessage(problem.to_owned()).into());
        }

        let to = self.recipient(to)?;
        let service_sid = message
            .get_messaging_service_sid()
            .or_else(|| non_empty(self.config.sms_service_sid.as_deref()));
        let from = if message.use_alphanumeric_sender
            && let Some(sender) = non_empty(self.config.alphanumeric_sender.as_deref())
        {
            Some(sender)
        } else {
            message.get_from().or_else(|| non_empty(self.config.from.as_deref()))
        };

        if from.is_none() && service_sid.is_none() {
            return Err(ChannelError::MissingFrom.into());
        }

        let mut params = Vec::new();
        let mut add = |name: &str, value: String| params.push((name.to_owned(), value));

        add("To", if message.whatsapp { whatsapp(&to) } else { to });

        if let Some(sid) = service_sid {
            add("MessagingServiceSid", sid.to_owned());
        }

        if let Some(from) = from {
            add(
                "From",
                if message.whatsapp {
                    whatsapp(from)
                } else {
                    from.to_owned()
                },
            );
        }

        let body = message.content.trim();

        if !body.is_empty() {
            add("Body", body.to_owned());
        }

        if self.config.shorten_urls {
            add("ShortenUrls", "true".to_owned());
        }

        for url in &message.media_urls {
            add("MediaUrl", url.clone());
        }

        for action in &message.persistent_action {
            add("PersistentAction", action.clone());
        }

        if let Some(sid) = &message.content_sid {
            add("ContentSid", sid.clone());

            if !message.content_variables.is_empty()
                && let Ok(json) = serde_json::to_string(&message.content_variables)
            {
                add("ContentVariables", json);
            }
        }

        let text = [
            ("StatusCallback", &message.status_callback),
            ("ApplicationSid", &message.application_sid),
            ("ContentRetention", &message.content_retention),
            ("AddressRetention", &message.address_retention),
            ("ScheduleType", &message.schedule_type),
            ("SendAt", &message.send_at),
            ("RiskCheck", &message.risk_check),
        ];

        for (name, value) in text {
            if let Some(value) = value.as_deref().filter(|value| !value.is_empty()) {
                add(name, value.to_owned());
            }
        }

        let flags = [
            ("ForceDelivery", message.force_delivery),
            ("ProvideFeedback", message.provide_feedback),
            ("SmartEncoded", message.smart_encoded),
            ("SendAsMms", message.send_as_mms),
        ];

        for (name, value) in flags {
            if let Some(value) = value {
                add(name, value.to_string());
            }
        }

        if let Some(price) = message.max_price {
            add("MaxPrice", price.to_string());
        }

        if let Some(seconds) = message.validity_period {
            add("ValidityPeriod", seconds.to_string());
        }

        if let Some(attempt) = message.attempt {
            add("Attempt", attempt.to_string());
        }

        Ok(params)
    }

    /// The form parameters of a Create Call request.
    pub(crate) fn call_params(&self, to: &str, message: &CallMessage) -> Result<Vec<(String, String)>> {
        self.credentials()?;

        if let Some(problem) = message.problem() {
            return Err(ChannelError::InvalidMessage(problem.to_owned()).into());
        }

        let to = self.recipient(to)?;
        let from = message
            .get_from()
            .or_else(|| non_empty(self.config.from.as_deref()))
            .ok_or(ChannelError::MissingFrom)?;

        let mut params = vec![("To".to_owned(), to), ("From".to_owned(), from.to_owned())];

        let optional = [
            ("Url", &message.url),
            ("Twiml", &message.twiml),
            ("ApplicationSid", &message.application_sid),
            ("Method", &message.method),
            ("StatusCallback", &message.status_callback),
            ("StatusCallbackMethod", &message.status_callback_method),
            ("FallbackUrl", &message.fallback_url),
            ("FallbackMethod", &message.fallback_method),
        ];

        for (name, value) in optional {
            if let Some(value) = value.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
                params.push((name.to_owned(), value.to_owned()));
            }
        }

        Ok(params)
    }

    fn recipient(&self, to: &str) -> Result<String> {
        let to = non_empty(self.config.debug_to.as_deref()).unwrap_or(to).trim();

        if to.is_empty() {
            return Err(ChannelError::InvalidReceiver.into());
        }

        Ok(to.to_owned())
    }

    fn credentials(&self) -> Result<(&str, &str)> {
        self.config
            .credentials()
            .ok_or_else(|| ChannelError::MissingCredentials.into())
    }

    async fn post(&self, resource: &str, params: &[(String, String)]) -> Result<Resource> {
        let (user, password) = self.credentials()?;
        let url = format!(
            "{}/{API_VERSION}/Accounts/{}/{resource}",
            self.config.api_url, self.config.account_sid
        );
        let response = self
            .client
            .post(url)
            .basic_auth(user, Some(password))
            .form(params)
            .send()
            .await?;

        parse(response).await
    }
}

async fn parse(response: reqwest::Response) -> Result<Resource> {
    let status = response.status();
    let bytes = response.bytes().await?;
    let body: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);

    if status.is_success() {
        return serde_json::from_value(body).map_err(|error| {
            Error::Api(ApiError::new(
                format!("Unexpected Twilio response: {error}"),
                0,
                status.as_u16(),
            ))
        });
    }

    let code = body
        .get("code")
        .and_then(Value::as_i64)
        .unwrap_or_else(|| i64::from(status.as_u16()));
    let message = body
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or("Unknown Twilio API error");
    let mut error = ApiError::new(message, code, status.as_u16());

    if let Some(url) = body.get("more_info").and_then(Value::as_str) {
        error = error.with_more_info(url);
    }

    Err(error.into())
}

fn non_empty(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

fn whatsapp(address: &str) -> String {
    if address.starts_with(WHATSAPP_PREFIX) {
        address.to_owned()
    } else {
        format!("{WHATSAPP_PREFIX}{address}")
    }
}

fn install_tls_provider() {
    static INSTALL: Once = Once::new();

    // reqwest is built without a crypto provider and panics building any client without one, so
    // install ring unless the application already chose a provider.
    INSTALL.call_once(|| {
        if rustls::crypto::CryptoProvider::get_default().is_none() {
            // rustls deprecates the ring provider (no post-quantum key exchange), but the
            // alternative compiles aws-lc's C sources, which laravel-rust avoids too.
            #[allow(deprecated)]
            let _ = rustls::crypto::ring::default_provider().install_default();
        }
    });
}

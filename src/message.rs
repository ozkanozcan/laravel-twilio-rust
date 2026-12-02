//! The message builders: [`SmsMessage`] (SMS, MMS, WhatsApp, content templates) and [`CallMessage`].
//!
//! They map to the PHP package's `TwilioSmsMessage`, `TwilioMmsMessage`,
//! `TwilioContentTemplateMessage` and `TwilioCallMessage`. One struct covers the first three, since
//! media and content templates are just more optional parameters.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// A text message: SMS, MMS (with [`media_url`](Self::media_url)), WhatsApp
/// (with [`whatsapp`](Self::whatsapp)) or a content template (with [`content_sid`](Self::content_sid)).
///
/// See <https://www.twilio.com/docs/messaging/api/message-resource#create-a-message-resource>.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SmsMessage {
    pub(crate) content: String,
    pub(crate) from: Option<String>,
    pub(crate) sender: Option<String>,
    pub(crate) use_alphanumeric_sender: bool,
    pub(crate) whatsapp: bool,
    pub(crate) messaging_service_sid: Option<String>,
    pub(crate) media_urls: Vec<String>,
    pub(crate) content_sid: Option<String>,
    pub(crate) content_variables: BTreeMap<String, String>,
    pub(crate) status_callback: Option<String>,
    pub(crate) application_sid: Option<String>,
    pub(crate) force_delivery: Option<bool>,
    pub(crate) max_price: Option<f64>,
    pub(crate) provide_feedback: Option<bool>,
    pub(crate) validity_period: Option<u32>,
    pub(crate) attempt: Option<u32>,
    pub(crate) content_retention: Option<String>,
    pub(crate) address_retention: Option<String>,
    pub(crate) smart_encoded: Option<bool>,
    pub(crate) persistent_action: Vec<String>,
    pub(crate) schedule_type: Option<String>,
    pub(crate) send_at: Option<String>,
    pub(crate) send_as_mms: Option<bool>,
    pub(crate) risk_check: Option<String>,
}

macro_rules! setter {
    ($(#[$doc:meta])* $name:ident, $field:ident, Option<$ty:ty>) => {
        $(#[$doc])*
        #[must_use]
        pub fn $name(mut self, value: impl Into<$ty>) -> Self {
            self.$field = Some(value.into());
            self
        }
    };
}

impl SmsMessage {
    /// A message with the given body.
    #[must_use]
    pub fn create(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            ..Self::default()
        }
    }

    /// An empty message; add a body, media or a content template.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the body.
    #[must_use]
    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.content = content.into();
        self
    }

    setter!(
        /// The sender number, short code or `whatsapp:` address (`From`).
        from,
        from,
        Option<String>
    );
    setter!(
        /// An alphanumeric sender id used as `From` (PHP `sender()`).
        sender,
        sender,
        Option<String>
    );
    setter!(
        /// The Messaging Service SID that picks the sender (`MessagingServiceSid`).
        messaging_service_sid,
        messaging_service_sid,
        Option<String>
    );
    setter!(
        /// URL that receives delivery status updates (`StatusCallback`).
        status_callback,
        status_callback,
        Option<String>
    );
    setter!(
        /// Application SID for the status callback (`ApplicationSid`).
        application_sid,
        application_sid,
        Option<String>
    );
    setter!(
        /// The SID of a content template, starting with `H` (`ContentSid`).
        content_sid,
        content_sid,
        Option<String>
    );
    setter!(
        /// `retain` or `discard` (`ContentRetention`).
        content_retention,
        content_retention,
        Option<String>
    );
    setter!(
        /// `retain` or `obfuscate` (`AddressRetention`).
        address_retention,
        address_retention,
        Option<String>
    );
    setter!(
        /// Use `fixed` with [`send_at`](Self::send_at) on a Messaging Service (`ScheduleType`).
        schedule_type,
        schedule_type,
        Option<String>
    );
    setter!(
        /// ISO 8601 time to send at (`SendAt`).
        send_at,
        send_at,
        Option<String>
    );
    setter!(
        /// `enable` or `disable` (`RiskCheck`).
        risk_check,
        risk_check,
        Option<String>
    );
    setter!(
        /// Deliver without validation (`ForceDelivery`).
        force_delivery,
        force_delivery,
        Option<bool>
    );
    setter!(
        /// Ask Twilio for delivery feedback (`ProvideFeedback`).
        provide_feedback,
        provide_feedback,
        Option<bool>
    );
    setter!(
        /// Replace look-alike Unicode characters with GSM-7 ones (`SmartEncoded`).
        smart_encoded,
        smart_encoded,
        Option<bool>
    );
    setter!(
        /// Send as one MMS regardless of media (`SendAsMms`).
        send_as_mms,
        send_as_mms,
        Option<bool>
    );
    setter!(
        /// Maximum price in USD (`MaxPrice`).
        max_price,
        max_price,
        Option<f64>
    );
    setter!(
        /// Seconds the message may stay queued (`ValidityPeriod`).
        validity_period,
        validity_period,
        Option<u32>
    );
    setter!(
        /// Total number of attempts including this one (`Attempt`).
        attempt,
        attempt,
        Option<u32>
    );

    /// Attach a media URL, which makes this an MMS. Call it again for more files (`MediaUrl`).
    #[must_use]
    pub fn media_url(mut self, url: impl Into<String>) -> Self {
        self.media_urls.push(url.into());
        self
    }

    /// Set the template variables, for example `[("1", "John")]` (`ContentVariables`).
    #[must_use]
    pub fn content_variables<K, V>(mut self, variables: impl IntoIterator<Item = (K, V)>) -> Self
    where
        K: Into<String>,
        V: Into<String>,
    {
        self.content_variables = variables.into_iter().map(|(k, v)| (k.into(), v.into())).collect();
        self
    }

    /// Rich actions for non-SMS channels, such as a WhatsApp location (`PersistentAction`).
    #[must_use]
    pub fn persistent_action(mut self, actions: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.persistent_action = actions.into_iter().map(Into::into).collect();
        self
    }

    /// Send through WhatsApp: the client adds the `whatsapp:` prefix to the recipient and the sender.
    ///
    /// The sender must be an approved WhatsApp sender in your Twilio account.
    #[must_use]
    pub fn whatsapp(mut self) -> Self {
        self.whatsapp = true;
        self
    }

    /// Use the configured `TWILIO_ALPHA_SENDER` as sender, replacing any `from` (PHP
    /// `canReceiveAlphanumericSender`).
    #[must_use]
    pub fn use_alphanumeric_sender(mut self) -> Self {
        self.use_alphanumeric_sender = true;
        self
    }

    /// The body.
    #[must_use]
    pub fn get_content(&self) -> &str {
        &self.content
    }

    /// The explicit sender: `from`, else the alphanumeric `sender`.
    #[must_use]
    pub fn get_from(&self) -> Option<&str> {
        self.from
            .as_deref()
            .filter(|from| !from.is_empty())
            .or_else(|| self.sender.as_deref().filter(|sender| !sender.is_empty()))
    }

    /// The Messaging Service SID set on this message.
    #[must_use]
    pub fn get_messaging_service_sid(&self) -> Option<&str> {
        self.messaging_service_sid.as_deref().filter(|sid| !sid.is_empty())
    }

    /// The media URLs.
    #[must_use]
    pub fn get_media_urls(&self) -> &[String] {
        &self.media_urls
    }

    /// Whether this message goes through WhatsApp.
    #[must_use]
    pub fn is_whatsapp(&self) -> bool {
        self.whatsapp
    }

    /// Why Twilio would refuse this message, when it is obvious without calling it.
    pub(crate) fn problem(&self) -> Option<&'static str> {
        if self.content.trim().is_empty() && self.media_urls.is_empty() && self.content_sid.is_none() {
            return Some("An SMS needs a body, a media URL or a content SID.");
        }

        if self.content.chars().count() > 1600 {
            return Some("An SMS body holds at most 1,600 characters.");
        }

        None
    }
}

/// A voice call that plays TwiML, fetched from a URL or given inline.
///
/// See <https://www.twilio.com/docs/voice/api/call-resource#create-a-call-resource>.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallMessage {
    pub(crate) url: Option<String>,
    pub(crate) twiml: Option<String>,
    pub(crate) from: Option<String>,
    pub(crate) status_callback: Option<String>,
    pub(crate) status_callback_method: Option<String>,
    pub(crate) method: Option<String>,
    pub(crate) fallback_url: Option<String>,
    pub(crate) fallback_method: Option<String>,
    pub(crate) application_sid: Option<String>,
}

impl CallMessage {
    /// A call whose TwiML Twilio fetches from `url` (PHP `TwilioCallMessage::url`).
    #[must_use]
    pub fn create(url: impl Into<String>) -> Self {
        Self {
            url: Some(url.into()),
            ..Self::default()
        }
    }

    /// A call that reads `text` aloud with `<Say>`. The text is XML escaped.
    #[must_use]
    pub fn say(text: impl AsRef<str>) -> Self {
        Self::default().twiml(format!("<Response><Say>{}</Say></Response>", escape_xml(text.as_ref())))
    }

    /// An empty call; set a URL or TwiML.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    setter!(
        /// URL that returns the call's TwiML (`Url`).
        url,
        url,
        Option<String>
    );
    setter!(
        /// Inline TwiML, at most 4,000 characters; ignored by Twilio when a URL is set (`Twiml`).
        twiml,
        twiml,
        Option<String>
    );
    setter!(
        /// The caller id: a Twilio number or verified number (`From`).
        from,
        from,
        Option<String>
    );
    setter!(
        /// URL that receives call status updates (`StatusCallback`).
        status_callback,
        status_callback,
        Option<String>
    );
    setter!(
        /// `GET` or `POST` (`StatusCallbackMethod`).
        status_callback_method,
        status_callback_method,
        Option<String>
    );
    setter!(
        /// `GET` or `POST` for the TwiML URL (`Method`).
        method,
        method,
        Option<String>
    );
    setter!(
        /// URL called when fetching or running the TwiML fails (`FallbackUrl`).
        fallback_url,
        fallback_url,
        Option<String>
    );
    setter!(
        /// `GET` or `POST` for the fallback URL (`FallbackMethod`).
        fallback_method,
        fallback_method,
        Option<String>
    );
    setter!(
        /// An Application SID that handles the call (`ApplicationSid`).
        application_sid,
        application_sid,
        Option<String>
    );

    /// The explicit caller id.
    #[must_use]
    pub fn get_from(&self) -> Option<&str> {
        self.from.as_deref().filter(|from| !from.is_empty())
    }

    /// The TwiML URL.
    #[must_use]
    pub fn get_url(&self) -> Option<&str> {
        self.url.as_deref()
    }

    pub(crate) fn problem(&self) -> Option<&'static str> {
        let empty = |value: &Option<String>| value.as_deref().is_none_or(|value| value.trim().is_empty());

        if empty(&self.url) && empty(&self.twiml) && empty(&self.application_sid) {
            return Some("A call needs a TwiML URL, inline TwiML or an application SID.");
        }

        if self.twiml.as_deref().is_some_and(|twiml| twiml.chars().count() > 4000) {
            return Some("Inline TwiML holds at most 4,000 characters.");
        }

        None
    }
}

/// What the `twilio` channel sends: a text message or a call.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TwilioMessage {
    /// SMS, MMS, WhatsApp or content template message.
    Sms(SmsMessage),
    /// Voice call.
    Call(CallMessage),
}

impl TwilioMessage {
    /// A text message with the given body.
    #[must_use]
    pub fn sms(content: impl Into<String>) -> Self {
        Self::Sms(SmsMessage::create(content))
    }

    /// A call that fetches TwiML from `url`.
    #[must_use]
    pub fn call(url: impl Into<String>) -> Self {
        Self::Call(CallMessage::create(url))
    }

    /// Why Twilio would refuse this message, when that is obvious without calling it (empty body,
    /// no TwiML, over-long text). The `twilio` channel runs this check when a notification is built.
    #[must_use]
    pub fn problem(&self) -> Option<&'static str> {
        match self {
            Self::Sms(message) => message.problem(),
            Self::Call(message) => message.problem(),
        }
    }
}

impl From<SmsMessage> for TwilioMessage {
    fn from(message: SmsMessage) -> Self {
        Self::Sms(message)
    }
}

impl From<CallMessage> for TwilioMessage {
    fn from(message: CallMessage) -> Self {
        Self::Call(message)
    }
}

impl From<&str> for TwilioMessage {
    fn from(content: &str) -> Self {
        Self::sms(content)
    }
}

impl From<String> for TwilioMessage {
    fn from(content: String) -> Self {
        Self::sms(content)
    }
}

fn escape_xml(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());

    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&apos;"),
            other => escaped.push(other),
        }
    }

    escaped
}

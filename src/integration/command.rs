use ::laravel::console::{Console, command};
use ::laravel::container::Inject;

use crate::client::TwilioClient;
use crate::message::{CallMessage, SmsMessage, TwilioMessage};

const DEFAULT_TEST_MESSAGE: &str = "Laravel Twilio: your Twilio notification channel is configured correctly.";

/// Send a test message or call to verify your Twilio configuration.
#[command("twilio:test")]
pub async fn twilio_test(
    /// Recipient number in E.164 form; defaults to TWILIO_DEBUG_TO.
    #[arg(long)]
    to: Option<String>,
    /// Custom test message.
    #[arg(long)]
    message: Option<String>,
    /// Send through WhatsApp.
    #[arg(long)]
    whatsapp: bool,
    /// Place a call that reads the message aloud instead of sending a text.
    #[arg(long)]
    call: bool,
    console: &mut Console,
    client: Inject<TwilioClient>,
) -> u8 {
    console.info("Testing Twilio connection...");

    match client.fetch_account().await {
        Ok(account) => {
            console.new_line();
            console.line(format!("Account SID: {}", account.sid));
            console.line(format!(
                "Account Name: {}",
                account.friendly_name.as_deref().unwrap_or("unknown")
            ));
            console.line(format!(
                "Account Status: {}",
                account.status.as_deref().unwrap_or("unknown")
            ));
            console.new_line();
        }
        Err(error) => {
            console.error(format!("Could not connect to Twilio: {error}"));

            return 1;
        }
    }

    let to = to
        .filter(|to| !to.is_empty())
        .or_else(|| client.config().debug_to.clone());

    let Some(to) = to else {
        console.warn("No recipient provided. Pass --to=+15551234567 or set TWILIO_DEBUG_TO. Skipping message send.");

        return 0;
    };

    let text = message
        .filter(|message| !message.is_empty())
        .unwrap_or_else(|| DEFAULT_TEST_MESSAGE.to_owned());

    let outgoing: TwilioMessage = if call {
        CallMessage::say(&text).into()
    } else if whatsapp {
        SmsMessage::create(text).whatsapp().into()
    } else {
        SmsMessage::create(text).into()
    };

    match client.send(&to, outgoing).await {
        Ok(resource) => {
            console.success(format!(
                "Test {} to [{to}] accepted by Twilio ({}, status: {}).",
                if call { "call" } else { "message" },
                resource.sid,
                resource.status.as_deref().unwrap_or("unknown"),
            ));

            0
        }
        Err(error) => {
            console.error(format!("Failed to send test message: {error}"));

            1
        }
    }
}

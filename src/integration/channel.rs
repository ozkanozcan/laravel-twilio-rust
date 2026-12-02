use ::laravel::notification;

use crate::client::TwilioClient;
use crate::message::TwilioMessage;

/// The `twilio` notification channel.
///
/// A notification builds a [`TwilioMessage`] with `#[via(Twilio)]` (an [`SmsMessage`](crate::SmsMessage)
/// or [`CallMessage`](crate::CallMessage) converts with `.into()`), and the notifiable implements
/// `Receives<Twilio>` to return the phone number, in E.164 form. Return `None` from `route` to
/// skip Twilio for that notifiable.
///
/// Like the PHP package, `TWILIO_ENABLED=false` turns the channel into a no-op, and Twilio errors
/// whose code is listed in `TWILIO_IGNORED_ERROR_CODES` are swallowed.
#[derive(Debug, Clone, Copy)]
pub struct Twilio;

#[notification::channel(name = "twilio")]
impl Twilio {
    async fn send(route: String, message: TwilioMessage) -> ::laravel::Result<()> {
        let client = ::laravel::resolve::<TwilioClient>().await?;

        if !client.config().enabled {
            return Ok(());
        }

        match client.send(&route, message).await {
            Ok(_) => Ok(()),
            Err(error)
                if error
                    .twilio_error_code()
                    .is_some_and(|code| client.config().is_ignored_error_code(code)) =>
            {
                tracing::debug!(%error, "[LaravelTwilio] Ignored Twilio error");

                Ok(())
            }
            Err(error) => Err(error.into()),
        }
    }

    fn check(message: &TwilioMessage) -> ::laravel::Result<()> {
        match message.problem() {
            Some(problem) => Err(::laravel::abort_with(500, problem)),
            None => Ok(()),
        }
    }
}

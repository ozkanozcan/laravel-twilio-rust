//! Sends a Twilio SMS notification through the `twilio` channel.
//!
//! ```shell
//! TWILIO_ACCOUNT_SID=AC... TWILIO_AUTH_TOKEN=... TWILIO_FROM=+15550001111 cargo run --example notification
//! ```
//!
//! In a real application the provider is registered in `src/app.rs` and notifications are sent
//! from handlers or jobs; this example boots a minimal application and sends one directly.

use laravel::Application;
use laravel::notification;
use laravel::notification::Receives;
use laravel_twilio::{SmsMessage, Twilio, TwilioMessage, TwilioServiceProvider};

/// A notifiable. Real applications usually implement `Receives<Twilio>` on their `User` model.
struct Customer {
    phone: Option<String>,
}

impl Receives<Twilio> for Customer {
    fn route(&self) -> Option<String> {
        self.phone.clone()
    }
}

struct AccountApproved {
    service: &'static str,
}

#[notification]
impl AccountApproved {
    #[via(Twilio)]
    fn twilio(&self, _customer: &Customer) -> TwilioMessage {
        SmsMessage::create(format!("Your {} account was approved!", self.service))
            .media_url("https://picsum.photos/300")
            .into()
    }
}

#[tokio::main]
async fn main() -> laravel::Result<()> {
    let app = Application::configure()
        .with_providers(|providers| {
            providers.add(TwilioServiceProvider);
        })
        .create();

    let customer = Customer {
        phone: Some("+15558675309".to_owned()),
    };

    app.scope(async || {
        notification::to(&customer)
            .send(AccountApproved { service: "Acme" })
            .await
    })
    .await?;

    println!("Notification sent.");

    Ok(())
}

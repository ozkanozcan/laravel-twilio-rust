//! The Laravel Rust integration, behind the `laravel` feature.
//!
//! Everything that touches the framework's API lives in this module so beta changes stay local.
//! The core ([`crate::TwilioClient`], [`crate::SmsMessage`]) never depends on it.

mod channel;
mod command;
mod config;
mod provider;

pub use channel::Twilio;
pub use config::TwilioConfig;
pub use provider::TwilioServiceProvider;

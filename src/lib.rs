//! Twilio notifications for [Laravel Rust](https://laravel.com/rust): SMS, MMS, WhatsApp and voice calls.
//!
//! The crate has two layers:
//!
//! - The **core** ([`TwilioClient`], [`SmsMessage`], [`CallMessage`], [`Error`]) does not depend on
//!   any framework and compiles with `--no-default-features`.
//! - The **`laravel` feature** (on by default) adds the integration in [`integration`]: a config
//!   section, the [`TwilioServiceProvider`], the `twilio` notification channel and the
//!   `twilio:test` command.
//!
//! The auth token and API key secret are never logged, are redacted from `Debug` output and are
//! stripped from transport errors.

mod client;
mod config;
mod error;
mod message;

#[cfg(feature = "laravel")]
pub mod integration;

pub use client::{Resource, TwilioClient};
pub use config::{ClientConfig, DEFAULT_API_URL, DEFAULT_IGNORED_ERROR_CODES};
pub use error::{ApiError, ChannelError, Error, Result};
pub use message::{CallMessage, SmsMessage, TwilioMessage};

#[cfg(feature = "laravel")]
pub use integration::{Twilio, TwilioConfig, TwilioServiceProvider};

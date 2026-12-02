//! The Twilio channel: a port of `laravel-notification-channels/twilio` 4.2.0.
//!
//! A notification builds a [`TwilioSmsMessage`], [`TwilioMmsMessage`], or [`TwilioCallMessage`] in
//! a `#[via(Twilio)]` method, and the notifiable's `Receives<Twilio>` route gives the phone number.

mod channel;
mod config;
mod message;

pub use channel::{Twilio, TwilioRoute};
pub use config::TwilioConfig;
pub use message::{TwilioCallMessage, TwilioMessage, TwilioMmsMessage, TwilioSmsMessage};

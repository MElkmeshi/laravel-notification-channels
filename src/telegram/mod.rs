//! The Telegram channel: a port of `laravel-notification-channels/telegram` 8.0.0.
//!
//! A notification builds a [`TelegramMessage`], [`TelegramFile`], or [`TelegramLocation`] in a
//! `#[via(Telegram)]` method, and the notifiable's `Receives<Telegram>` route gives the chat ID.

mod channel;
mod config;
mod file;
mod location;
mod message;
mod shared;

pub use channel::{Telegram, TelegramPayload};
pub use config::TelegramConfig;
pub use file::{FileType, TelegramFile};
pub use location::TelegramLocation;
pub use message::TelegramMessage;
pub use shared::{ButtonStyle, InlineButton, ParseMode};

//! Web Push, Telegram, Twilio, and FCM notification channels for Laravel Rust: a port of the
//! [laravel-notification-channels](https://laravel-notification-channels.com) packages
//! `webpush` 13.0.1, `telegram` 8.0.0, `twilio` 4.2.0, and `fcm` 6.2.0.
//!
//! Each channel sits behind a Cargo feature of the same name (`webpush`, `telegram`, `twilio`, `fcm`);
//! all four are on by default. Register [`NotificationChannelsServiceProvider`] in `src/app.rs`.

#![cfg_attr(docsrs, feature(doc_cfg))]

mod provider;

#[cfg(feature = "fcm")]
pub mod fcm;
#[cfg(feature = "telegram")]
pub mod telegram;
#[cfg(feature = "twilio")]
pub mod twilio;
#[cfg(feature = "webpush")]
pub mod webpush;

pub use provider::NotificationChannelsServiceProvider;

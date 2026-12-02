//! The Firebase Cloud Messaging channels: a port of `laravel-notification-channels/fcm` 6.2.0.
//!
//! Messages go out through [`laravel_firebase::Messaging`], so register
//! `laravel_firebase::FirebaseServiceProvider` and set `FIREBASE_CREDENTIALS`. A notification
//! builds an [`FcmMessage`] in a `#[via(Fcm)]` or `#[via(FcmTopic)]` method.

mod channel;
mod message;

pub use channel::{Fcm, FcmTopic, NotificationFailed};
pub use message::{FcmMessage, FcmNotification};

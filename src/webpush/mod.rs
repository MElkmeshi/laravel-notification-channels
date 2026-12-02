//! The Web Push channel: a port of `laravel-notification-channels/webpush` 13.0.1.
//!
//! Subscriptions live in the `push_subscriptions` table. A notifiable implements
//! [`HasPushSubscriptions`] to manage them and `Receives<WebPush>` to receive notifications, and a
//! notification builds a [`WebPushMessage`] in a `#[via(WebPush)]` method.

mod channel;
mod command;
mod config;
mod message;
mod subscription;
mod vapid;

pub use channel::{NotificationFailed, NotificationSent, WebPush};
pub use config::WebPushConfig;
pub use message::{Urgency, WebPushAction, WebPushMessage, WebPushOptions};
pub use subscription::{ContentEncoding, HasPushSubscriptions, PushRoute, PushSubscription};
pub use vapid::{VapidKeys, create_vapid_keys};

pub(crate) use command::VapidKeysGenerate;

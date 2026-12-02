//! `PushSubscription` and `HasPushSubscriptions`.

use std::future::Future;

use laravel::Enum;
use laravel::db::{Builder, Value};
use laravel::model::{Model, create, model, update};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// The content encoding a browser asked for when it subscribed: PHP's `ContentEncoding`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum ContentEncoding {
    /// `aesgcm`, the legacy draft encoding. Not supported for sending in this version: messages to
    /// such subscriptions fail with [`NotificationFailed`](crate::webpush::NotificationFailed).
    Aesgcm,
    /// `aes128gcm` (RFC 8188), which every current browser uses.
    Aes128gcm,
}

/// A browser's push subscription: the PHP package's `PushSubscription` model, in the
/// `push_subscriptions` table.
#[model(table = "push_subscriptions")]
pub struct PushSubscription {
    /// The key.
    pub id: i64,
    /// The morph name of the model that owns the subscription.
    pub subscribable_type: String,
    /// The key of the model that owns the subscription.
    pub subscribable_id: i64,
    /// The push service URL the browser gave.
    pub endpoint: String,
    /// The browser's public key (`keys.p256dh`), URL-safe base64.
    pub public_key: Option<String>,
    /// The browser's auth secret (`keys.auth`), URL-safe base64.
    pub auth_token: Option<String>,
    /// The content encoding, or `None` for `aes128gcm`.
    pub content_encoding: Option<ContentEncoding>,
    /// `created_at`.
    pub created_at: Option<Timestamp>,
    /// `updated_at`.
    pub updated_at: Option<Timestamp>,
}

impl PushSubscription {
    /// The longest endpoint the column holds: `ENDPOINT_MAX_LENGTH`.
    pub const ENDPOINT_MAX_LENGTH: usize = 1024;

    /// The subscription with this endpoint: `findByEndpoint`.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    pub async fn find_by_endpoint(endpoint: &str) -> laravel::Result<Option<Self>> {
        Self::first_where(Self::endpoint.eq(endpoint.to_owned())).await
    }
}

/// Where a notifiable's push subscriptions are: its morph name and key. The [`WebPush`] channel
/// loads the subscriptions when it sends, as PHP's `routeNotificationForWebPush` does.
///
/// [`WebPush`]: crate::webpush::WebPush
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PushRoute {
    /// The notifiable's morph name.
    pub subscribable_type: String,
    /// The notifiable's key.
    pub subscribable_id: i64,
}

/// A model that owns push subscriptions: the PHP package's `HasPushSubscriptions` trait.
///
/// ```ignore
/// use laravel_notification_channels::webpush::{HasPushSubscriptions, PushRoute, WebPush};
/// use laravel::notification::Receives;
///
/// impl HasPushSubscriptions for User {}
///
/// impl Receives<WebPush> for User {
///     fn route(&self) -> Option<PushRoute> {
///         Some(self.push_route())
///     }
/// }
/// ```
pub trait HasPushSubscriptions: Model + Sync {
    /// Where this model's subscriptions are, for `Receives<WebPush>::route`.
    fn push_route(&self) -> PushRoute {
        PushRoute {
            subscribable_type: Self::META.morph.to_owned(),
            subscribable_id: integer_key(self).unwrap_or_default(),
        }
    }

    /// A query for this model's subscriptions: `pushSubscriptions`.
    fn push_subscriptions(&self) -> Builder<PushSubscription> {
        let route = self.push_route();
        PushSubscription::query()
            .filter(PushSubscription::subscribable_type.eq(route.subscribable_type))
            .filter(PushSubscription::subscribable_id.eq(route.subscribable_id))
    }

    /// Whether this model owns the subscription: `ownsPushSubscription`.
    fn owns_push_subscription(&self, subscription: &PushSubscription) -> bool {
        let route = self.push_route();
        integer_key(self).is_some()
            && subscription.subscribable_id == route.subscribable_id
            && subscription.subscribable_type == route.subscribable_type
    }

    /// Update the subscription with this endpoint, or create it: `updatePushSubscription`.
    ///
    /// A subscription with the same endpoint that another model owns is deleted first, as in PHP.
    fn update_push_subscription(
        &self,
        endpoint: &str,
        key: Option<&str>,
        token: Option<&str>,
        content_encoding: Option<ContentEncoding>,
    ) -> impl Future<Output = laravel::Result<PushSubscription>> + Send {
        let endpoint = endpoint.to_owned();
        let key = key.map(str::to_owned);
        let token = token.map(str::to_owned);
        async move {
            let existing = PushSubscription::find_by_endpoint(&endpoint).await?;
            if let Some(mut subscription) = existing {
                if self.owns_push_subscription(&subscription) {
                    update!(subscription {
                        public_key: key,
                        auth_token: token,
                        content_encoding: content_encoding,
                    })
                    .await?;
                    return Ok(subscription);
                }
                subscription.delete().await?;
            }
            let route = self.push_route();
            create!(PushSubscription {
                subscribable_type: route.subscribable_type,
                subscribable_id: route.subscribable_id,
                endpoint: endpoint,
                public_key: key,
                auth_token: token,
                content_encoding: content_encoding,
            })
            .await
        }
    }

    /// Delete this model's subscription with this endpoint: `deletePushSubscription`.
    fn delete_push_subscription(&self, endpoint: &str) -> impl Future<Output = laravel::Result<()>> + Send {
        let query = self
            .push_subscriptions()
            .filter(PushSubscription::endpoint.eq(endpoint.to_owned()));
        async move {
            query.delete().await?;
            Ok(())
        }
    }
}

/// The model's key as an integer, for `subscribable_id`.
fn integer_key<M: Model>(model: &M) -> Option<i64> {
    let key = M::META.key.name();
    let field = M::META.columns.iter().find(|field| field.name == key)?;
    match (field.value)(model) {
        Value::SmallInteger(value) => value.map(i64::from),
        Value::Integer(value) => value.map(i64::from),
        Value::BigInteger(value) => value,
        Value::UnsignedInteger(value) => value.and_then(|value| i64::try_from(value).ok()),
        _ => None,
    }
}

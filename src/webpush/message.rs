//! `WebPushMessage`.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// A notification's action button: an entry of `actions`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebPushAction {
    /// The button's text.
    pub title: String,
    /// The action's name, which the service worker's `notificationclick` event receives.
    pub action: String,
    /// The button's icon URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

/// How urgent a message is: the `Urgency` header (RFC 8030).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Urgency {
    /// `very-low`.
    VeryLow,
    /// `low`.
    Low,
    /// `normal`.
    Normal,
    /// `high`.
    High,
}

impl Urgency {
    /// The header value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::VeryLow => "very-low",
            Self::Low => "low",
            Self::Normal => "normal",
            Self::High => "high",
        }
    }
}

/// The delivery options of a message: PHP's `options()` array (`TTL`, `urgency`, `topic`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebPushOptions {
    /// How many seconds the push service keeps an undelivered message: `TTL`. Without it, four
    /// weeks (2,419,200 seconds), the PHP library's default.
    pub ttl: Option<u32>,
    /// `urgency`.
    pub urgency: Option<Urgency>,
    /// A topic: a newer message with the same topic replaces an undelivered one. `topic`.
    pub topic: Option<String>,
}

/// A Web Push notification: the PHP package's `WebPushMessage`.
///
/// The service worker receives the message's JSON (the fields that are set) and usually passes it
/// to `showNotification`. See
/// <https://developer.mozilla.org/en-US/docs/Web/API/ServiceWorkerRegistration/showNotification>.
///
/// ```
/// use laravel_notification_channels::webpush::WebPushMessage;
///
/// let message = WebPushMessage::new()
///     .title("Approved!")
///     .icon("/approved-icon.png")
///     .body("Your account was approved!")
///     .action("View account", "view_account")
///     .ttl(3600);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebPushMessage {
    title: Option<String>,
    actions: Vec<WebPushAction>,
    badge: Option<String>,
    body: Option<String>,
    dir: Option<String>,
    icon: Option<String>,
    image: Option<String>,
    lang: Option<String>,
    renotify: Option<bool>,
    require_interaction: Option<bool>,
    tag: Option<String>,
    vibrate: Vec<u32>,
    data: Option<Value>,
    options: WebPushOptions,
}

impl WebPushMessage {
    /// An empty message.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The notification's title: `title`.
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Add an action button: `action`.
    #[must_use]
    pub fn action(mut self, title: impl Into<String>, action: impl Into<String>) -> Self {
        self.actions.push(WebPushAction {
            title: title.into(),
            action: action.into(),
            icon: None,
        });
        self
    }

    /// Add an action button with an icon: `action($title, $action, $icon)`.
    #[must_use]
    pub fn action_with_icon(
        mut self,
        title: impl Into<String>,
        action: impl Into<String>,
        icon: impl Into<String>,
    ) -> Self {
        self.actions.push(WebPushAction {
            title: title.into(),
            action: action.into(),
            icon: Some(icon.into()),
        });
        self
    }

    /// The badge URL: `badge`.
    #[must_use]
    pub fn badge(mut self, value: impl Into<String>) -> Self {
        self.badge = Some(value.into());
        self
    }

    /// The body text: `body`.
    #[must_use]
    pub fn body(mut self, value: impl Into<String>) -> Self {
        self.body = Some(value.into());
        self
    }

    /// The text direction (`auto`, `ltr`, or `rtl`): `dir`.
    #[must_use]
    pub fn dir(mut self, value: impl Into<String>) -> Self {
        self.dir = Some(value.into());
        self
    }

    /// The icon URL: `icon`.
    #[must_use]
    pub fn icon(mut self, value: impl Into<String>) -> Self {
        self.icon = Some(value.into());
        self
    }

    /// The image URL: `image`.
    #[must_use]
    pub fn image(mut self, value: impl Into<String>) -> Self {
        self.image = Some(value.into());
        self
    }

    /// The language tag: `lang`.
    #[must_use]
    pub fn lang(mut self, value: impl Into<String>) -> Self {
        self.lang = Some(value.into());
        self
    }

    /// Alert the user again when the notification replaces one with the same tag: `renotify`.
    #[must_use]
    pub fn renotify(mut self, value: bool) -> Self {
        self.renotify = Some(value);
        self
    }

    /// Keep the notification until the user dismisses it: `requireInteraction`.
    #[must_use]
    pub fn require_interaction(mut self, value: bool) -> Self {
        self.require_interaction = Some(value);
        self
    }

    /// The tag that groups notifications: `tag`.
    #[must_use]
    pub fn tag(mut self, value: impl Into<String>) -> Self {
        self.tag = Some(value.into());
        self
    }

    /// The vibration pattern in milliseconds: `vibrate`.
    #[must_use]
    pub fn vibrate(mut self, value: impl Into<Vec<u32>>) -> Self {
        self.vibrate = value.into();
        self
    }

    /// Arbitrary data for the service worker: `data`.
    #[must_use]
    pub fn data(mut self, value: impl Serialize) -> Self {
        self.data = serde_json::to_value(value).ok();
        self
    }

    /// The delivery options: `options`.
    #[must_use]
    pub fn options(mut self, options: WebPushOptions) -> Self {
        self.options = options;
        self
    }

    /// The `TTL` option, in seconds.
    #[must_use]
    pub fn ttl(mut self, seconds: u32) -> Self {
        self.options.ttl = Some(seconds);
        self
    }

    /// The `urgency` option.
    #[must_use]
    pub fn urgency(mut self, urgency: Urgency) -> Self {
        self.options.urgency = Some(urgency);
        self
    }

    /// The `topic` option.
    #[must_use]
    pub fn topic(mut self, topic: impl Into<String>) -> Self {
        self.options.topic = Some(topic.into());
        self
    }

    /// The delivery options: `getOptions`.
    #[must_use]
    pub fn get_options(&self) -> &WebPushOptions {
        &self.options
    }

    /// The payload the service worker receives: `toArray`. As in PHP, fields that are unset,
    /// `false`, empty, or zero are left out.
    #[must_use]
    pub fn to_array(&self) -> Map<String, Value> {
        let mut map = Map::new();
        let mut put = |key: &str, value: Value| {
            if !is_falsy(&value) {
                map.insert(key.to_owned(), value);
            }
        };
        fn json<T: Serialize>(value: &T) -> Value {
            serde_json::to_value(value).unwrap_or(Value::Null)
        }
        put("title", json(&self.title));
        put("actions", json(&self.actions));
        put("badge", json(&self.badge));
        put("body", json(&self.body));
        put("dir", json(&self.dir));
        put("icon", json(&self.icon));
        put("image", json(&self.image));
        put("lang", json(&self.lang));
        put("renotify", json(&self.renotify));
        put("requireInteraction", json(&self.require_interaction));
        put("tag", json(&self.tag));
        put("vibrate", json(&self.vibrate));
        put("data", self.data.clone().unwrap_or(Value::Null));
        map
    }
}

/// PHP's `array_filter` without a callback drops these.
fn is_falsy(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::Bool(value) => !value,
        Value::Number(number) => number.as_f64() == Some(0.0),
        Value::String(text) => text.is_empty() || text == "0",
        Value::Array(items) => items.is_empty(),
        Value::Object(map) => map.is_empty(),
    }
}

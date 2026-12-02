//! `FcmMessage` and `Resources\Notification`.

use std::collections::BTreeMap;

use laravel_firebase::{CloudMessage, MessageTarget, Notification};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// A notification's title, body, and image: `Resources\Notification`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FcmNotification {
    /// `title`.
    pub title: Option<String>,
    /// `body`.
    pub body: Option<String>,
    /// The image's URL: `image`.
    pub image: Option<String>,
}

impl FcmNotification {
    /// An empty notification: `create`.
    #[must_use]
    pub fn create() -> Self {
        Self::default()
    }

    /// `title`.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// `body`.
    #[must_use]
    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.body = Some(body.into());
        self
    }

    /// `image`.
    #[must_use]
    pub fn image(mut self, image: impl Into<String>) -> Self {
        self.image = Some(image.into());
        self
    }

    /// `toArray`: the fields that are set and not empty.
    #[must_use]
    pub fn to_array(&self) -> Map<String, Value> {
        [("title", &self.title), ("body", &self.body), ("image", &self.image)]
            .into_iter()
            .filter_map(|(key, value)| {
                value
                    .as_ref()
                    .filter(|value| !value.is_empty())
                    .map(|value| (key.to_owned(), Value::String(value.clone())))
            })
            .collect()
    }
}

/// A Cloud Messaging message: the PHP package's `FcmMessage`.
///
/// ```
/// use laravel_notification_channels::fcm::{FcmMessage, FcmNotification};
///
/// let message = FcmMessage::create()
///     .notification(FcmNotification::create().title("Account Activated").body("Welcome!"))
///     .data([("account_id", "42")])
///     .android(serde_json::json!({ "notification": { "color": "#0A0A0A" } }));
/// ```
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FcmMessage {
    name: Option<String>,
    token: Option<String>,
    topic: Option<String>,
    condition: Option<String>,
    data: BTreeMap<String, String>,
    custom: Map<String, Value>,
    notification: Option<FcmNotification>,
    project: Option<String>,
}

impl FcmMessage {
    /// An empty message: `create`.
    #[must_use]
    pub fn create() -> Self {
        Self::default()
    }

    /// `name`. FCM sets a message's name itself, so it's kept in [`to_array`](Self::to_array)
    /// only and not sent.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// A registration token: `token`. The [`Fcm`](crate::fcm::Fcm) channel sends to the
    /// notifiable's tokens instead.
    #[must_use]
    pub fn token(mut self, token: impl Into<String>) -> Self {
        self.token = Some(token.into());
        self
    }

    /// The topic, for the [`FcmTopic`](crate::fcm::FcmTopic) channel: `topic`.
    #[must_use]
    pub fn topic(mut self, topic: impl Into<String>) -> Self {
        self.topic = Some(topic.into());
        self
    }

    /// The topic, if set.
    #[must_use]
    pub fn get_topic(&self) -> Option<&str> {
        self.topic.as_deref()
    }

    /// A topic condition: `condition`.
    #[must_use]
    pub fn condition(mut self, condition: impl Into<String>) -> Self {
        self.condition = Some(condition.into());
        self
    }

    /// The data payload: `data`. FCM takes string values only, which the types guarantee here.
    #[must_use]
    pub fn data<K: Into<String>, V: Into<String>>(mut self, data: impl IntoIterator<Item = (K, V)>) -> Self {
        self.data = data
            .into_iter()
            .map(|(key, value)| (key.into(), value.into()))
            .collect();
        self
    }

    /// Other fields of FCM's message, such as `android`, `apns`, `webpush`, or `fcm_options`:
    /// `custom`.
    #[must_use]
    pub fn custom(mut self, custom: Map<String, Value>) -> Self {
        self.custom = custom;
        self
    }

    /// The Android options: `android`.
    #[must_use]
    pub fn android(mut self, options: Value) -> Self {
        self.custom.insert("android".to_owned(), options);
        self
    }

    /// The Apple options: `ios`, sent as `apns`.
    #[must_use]
    pub fn ios(mut self, options: Value) -> Self {
        self.custom.insert("apns".to_owned(), options);
        self
    }

    /// The notification: `notification`.
    #[must_use]
    pub fn notification(mut self, notification: FcmNotification) -> Self {
        self.notification = Some(notification);
        self
    }

    /// Send through another Firebase project of `config/firebase.php`: the queueable form of
    /// PHP's `usingClient`.
    #[must_use]
    pub fn using_project(mut self, project: impl Into<String>) -> Self {
        self.project = Some(project.into());
        self
    }

    pub(crate) fn project(&self) -> Option<&str> {
        self.project.as_deref()
    }

    /// `toArray`: the fields that are set and not empty, then the custom fields.
    #[must_use]
    pub fn to_array(&self) -> Map<String, Value> {
        let mut array = Map::new();
        let mut put = |key: &str, value: Option<Value>| {
            if let Some(value) = value {
                array.insert(key.to_owned(), value);
            }
        };
        let text = |value: &Option<String>| value.clone().filter(|value| !value.is_empty()).map(Value::String);
        put("name", text(&self.name));
        put(
            "data",
            (!self.data.is_empty()).then(|| serde_json::to_value(&self.data).unwrap_or(Value::Null)),
        );
        put("token", text(&self.token));
        put("topic", text(&self.topic));
        put("condition", text(&self.condition));
        put(
            "notification",
            self.notification
                .as_ref()
                .map(FcmNotification::to_array)
                .filter(|notification| !notification.is_empty())
                .map(Value::Object),
        );
        array.extend(self.custom.clone());
        array
    }

    /// The message for `laravel-firebase`, without a target.
    pub(crate) fn cloud_message(&self) -> laravel::Result<CloudMessage> {
        let mut message = CloudMessage::new();
        if let Some(notification) = &self.notification {
            message = message.with_notification(Notification {
                title: notification.title.clone(),
                body: notification.body.clone(),
                image_url: notification.image.clone(),
            });
        }
        if !self.data.is_empty() {
            message = message.with_data(self.data.clone());
        }
        for (key, value) in &self.custom {
            message = match key.as_str() {
                "android" => message.with_android_config(value.clone()),
                "apns" => message.with_apns_config(value.clone()),
                "webpush" => message.with_web_push_config(value.clone()),
                "fcm_options" => message.with_fcm_options(value.clone()),
                other => {
                    return Err(laravel::Error::msg(format!(
                        "The custom FCM field `{other}` can't be sent: laravel-firebase sends `android`, `apns`, `webpush`, and `fcm_options`."
                    )));
                }
            };
        }
        Ok(message)
    }

    /// The message's own target, for the topic channel.
    pub(crate) fn with_target(message: CloudMessage, target: MessageTarget) -> laravel::Result<CloudMessage> {
        Ok(message.with_target(target)?)
    }
}

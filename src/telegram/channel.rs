//! `TelegramChannel` and the Bot API calls of `Telegram`.

use laravel::http::client::{self, Attachment, Response};
use laravel::notification;
use laravel::time::ToSpan as _;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::config::TelegramConfig;
use super::file::TelegramFile;
use super::location::TelegramLocation;
use super::message::TelegramMessage;
use super::shared::{Shared, form_value};

/// The longest `retry_after` worth waiting for; a longer one fails at once: `MAX_RETRY_AFTER`.
const MAX_RETRY_AFTER: i64 = 60;

/// Sends Telegram messages through the Bot API: `TelegramChannel`.
///
/// The route is the chat ID. A message's own [`to`](TelegramMessage::to) takes its place.
///
/// ```ignore
/// use laravel::notification::Receives;
/// use laravel_notification_channels::telegram::Telegram;
///
/// impl Receives<Telegram> for User {
///     fn route(&self) -> Option<String> {
///         self.telegram_user_id.map(|id| id.to_string())
///     }
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Telegram;

/// Any message the [`Telegram`] channel sends. A `#[via(Telegram)]` method may return a
/// [`TelegramMessage`], [`TelegramFile`], [`TelegramLocation`], or a string.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TelegramPayload {
    /// A text message.
    Message(TelegramMessage),
    /// A file.
    File(TelegramFile),
    /// A location.
    Location(TelegramLocation),
}

impl From<TelegramMessage> for TelegramPayload {
    fn from(message: TelegramMessage) -> Self {
        Self::Message(message)
    }
}

impl From<TelegramFile> for TelegramPayload {
    fn from(file: TelegramFile) -> Self {
        Self::File(file)
    }
}

impl From<TelegramLocation> for TelegramPayload {
    fn from(location: TelegramLocation) -> Self {
        Self::Location(location)
    }
}

impl From<&str> for TelegramPayload {
    fn from(content: &str) -> Self {
        Self::Message(TelegramMessage::create(content))
    }
}

impl From<String> for TelegramPayload {
    fn from(content: String) -> Self {
        Self::Message(TelegramMessage::create(content))
    }
}

impl TelegramPayload {
    fn shared(&self) -> &Shared {
        match self {
            Self::Message(message) => &message.shared,
            Self::File(file) => &file.shared,
            Self::Location(location) => &location.shared,
        }
    }
}

#[notification::channel(name = "telegram")]
impl Telegram {
    async fn send(chat_id: String, message: TelegramPayload) -> laravel::Result<()> {
        deliver(chat_id, message).await
    }
}

async fn deliver(route: String, message: TelegramPayload) -> laravel::Result<()> {
    let shared = message.shared();
    if !shared.send_condition.unwrap_or(true) {
        return Ok(());
    }
    let chat_id = match shared.payload.get("chat_id").and_then(form_value) {
        Some(chat_id) => chat_id,
        None => route,
    };

    let config = laravel::config().section::<TelegramConfig>().clone();
    let token = shared.token.clone().or(config.token).unwrap_or_default();
    if token.trim().is_empty() {
        return Err(laravel::Error::msg(
            "You must provide your telegram bot token to make any API requests.",
        ));
    }
    let api = Api {
        base: format!("{}/bot{token}", config.base_uri.trim_end_matches('/')),
    };

    match message {
        TelegramPayload::Message(message) => {
            let mut params = message.to_array();
            params.insert("chat_id".to_owned(), Value::String(chat_id));
            if !message.should_chunk() {
                return api.call("sendMessage", &params, None).await;
            }
            // `sendChunkedMessage`: the keyboard goes with the last chunk only.
            let reply_markup = params.remove("reply_markup");
            let texts = message.texts();
            let last = texts.len() - 1;
            for (index, text) in texts.into_iter().enumerate() {
                let mut payload = params.clone();
                payload.insert("text".to_owned(), Value::String(text));
                if index == last
                    && let Some(markup) = &reply_markup
                {
                    payload.insert("reply_markup".to_owned(), markup.clone());
                }
                api.call("sendMessage", &payload, None).await?;
                if index != last {
                    laravel::task::sleep(1.second()).await;
                }
            }
            Ok(())
        }
        TelegramPayload::File(file) => {
            let mut params = file.to_array();
            params.insert("chat_id".to_owned(), Value::String(chat_id));
            api.call(&file.file_type().method(), &params, file.upload()).await
        }
        TelegramPayload::Location(location) => {
            let mut params = location.to_array();
            params.insert("chat_id".to_owned(), Value::String(chat_id));
            api.call("sendLocation", &params, None).await
        }
    }
}

struct Api {
    base: String,
}

impl Api {
    /// `Telegram::sendRequest`: posts the parameters, and retries once after a `429` whose
    /// `retry_after` is at most a minute.
    async fn call(
        &self,
        method: &str,
        params: &Map<String, Value>,
        upload: Option<&super::file::Upload>,
    ) -> laravel::Result<()> {
        let mut retried = false;
        loop {
            let response = self.post(method, params, upload).await?;
            if response.successful() {
                return Ok(());
            }
            if !retried && let Some(seconds) = retry_after(&response) {
                retried = true;
                laravel::task::sleep(seconds.seconds()).await;
                continue;
            }
            response.ensure_successful()?;
            return Ok(());
        }
    }

    async fn post(
        &self,
        method: &str,
        params: &Map<String, Value>,
        upload: Option<&super::file::Upload>,
    ) -> laravel::Result<Response> {
        let url = format!("{}/{method}", self.base);
        let request = match upload {
            None => {
                let fields: Vec<(String, String)> = params
                    .iter()
                    .filter_map(|(key, value)| form_value(value).map(|value| (key.clone(), value)))
                    .collect();
                client::post(url).form(fields)
            }
            Some(upload) => {
                // Guzzle's multipart casts `false` to an empty string.
                let fields: Vec<(String, String)> = params
                    .iter()
                    .map(|(key, value)| {
                        let value = match value {
                            Value::Bool(false) | Value::Null => String::new(),
                            other => form_value(other).unwrap_or_default(),
                        };
                        (key.clone(), value)
                    })
                    .collect();
                client::post(url)
                    .attach(
                        &upload.name,
                        Attachment::from_data(upload.contents.clone(), upload.filename.clone()),
                    )
                    .form(fields)
            }
        };
        Ok(request.timeout(30.seconds()).await?)
    }
}

/// `retryAfter`: the seconds to wait after a `429`, or `None` when it isn't worth retrying.
fn retry_after(response: &Response) -> Option<i64> {
    if response.status().as_u16() != 429 {
        return None;
    }
    let seconds = response
        .json::<Value>()
        .ok()
        .and_then(|body| body["parameters"]["retry_after"].as_i64())
        .unwrap_or(1);
    (seconds <= MAX_RETRY_AFTER).then_some(seconds)
}

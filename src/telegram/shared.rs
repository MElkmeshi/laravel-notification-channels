//! `Traits\HasSharedLogic` and `Enums\ParseMode`.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

/// How Telegram parses a message's text: `Enums\ParseMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ParseMode {
    /// `Markdown`, the legacy Markdown style.
    Markdown,
    /// `MarkdownV2`.
    MarkdownV2,
    /// `HTML`.
    #[serde(rename = "HTML")]
    Html,
}

impl ParseMode {
    /// The Bot API value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Markdown => "Markdown",
            Self::MarkdownV2 => "MarkdownV2",
            Self::Html => "HTML",
        }
    }
}

/// An inline button's color (Bot API 9.4): the `$style` argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ButtonStyle {
    /// `danger` (red).
    Danger,
    /// `success` (green).
    Success,
    /// `primary` (blue).
    Primary,
}

/// An inline keyboard button with every option of PHP's `button`, `buttonWithCallback`,
/// `buttonWithWebApp`, and `disabledButton`, for [`inline_button`](crate::telegram::TelegramMessage::inline_button).
#[derive(Debug, Clone, PartialEq)]
pub struct InlineButton {
    button: Map<String, Value>,
    columns: usize,
}

impl InlineButton {
    fn new(text: impl Into<String>, key: &str, value: Value) -> Self {
        let mut button = Map::new();
        button.insert("text".to_owned(), Value::String(text.into()));
        button.insert(key.to_owned(), value);
        Self { button, columns: 2 }
    }

    /// A button that opens a URL.
    #[must_use]
    pub fn url(text: impl Into<String>, url: impl Into<String>) -> Self {
        Self::new(text, "url", Value::String(url.into()))
    }

    /// A button that sends callback data to the bot.
    #[must_use]
    pub fn callback(text: impl Into<String>, data: impl Into<String>) -> Self {
        Self::new(text, "callback_data", Value::String(data.into()))
    }

    /// A button that opens a Web App.
    #[must_use]
    pub fn web_app(text: impl Into<String>, url: impl Into<String>) -> Self {
        Self::new(text, "web_app", json!({ "url": url.into() }))
    }

    /// A button that does nothing.
    #[must_use]
    pub fn disabled(text: impl Into<String>) -> Self {
        Self::new(text, "disabled", json!({}))
    }

    /// How many buttons a row holds, 2 by default.
    #[must_use]
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = columns;
        self
    }

    /// The button's color.
    #[must_use]
    pub fn style(mut self, style: ButtonStyle) -> Self {
        self.button
            .insert("style".to_owned(), serde_json::to_value(style).unwrap_or(Value::Null));
        self
    }

    /// A custom emoji shown as the button's icon.
    #[must_use]
    pub fn icon_custom_emoji_id(mut self, id: impl Into<String>) -> Self {
        self.button
            .insert("icon_custom_emoji_id".to_owned(), Value::String(id.into()));
        self
    }
}

/// The state every Telegram message type shares: `HasSharedLogic`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Shared {
    pub(crate) token: Option<String>,
    pub(crate) payload: Map<String, Value>,
    keyboards: Vec<Value>,
    buttons: Vec<Value>,
    reply_markup: Map<String, Value>,
    force_reply: Option<bool>,
    pub(crate) send_condition: Option<bool>,
}

impl Shared {
    pub(crate) fn set(&mut self, key: &str, value: impl Into<Value>) {
        self.payload.insert(key.to_owned(), value.into());
    }

    pub(crate) fn json_payload(&mut self, key: &str, value: &Value) {
        self.set(key, value.to_string());
    }

    pub(crate) fn keyboard_markup(&mut self, markup: Map<String, Value>) {
        self.reply_markup = markup.clone();
        let mut markup = markup;
        if let Some(force) = self.force_reply
            && (markup.contains_key("inline_keyboard") || markup.contains_key("keyboard"))
        {
            markup.insert("force_reply".to_owned(), Value::Bool(force));
        }
        self.set("reply_markup", Value::Object(markup).to_string());
    }

    pub(crate) fn force_reply(&mut self, force: bool) {
        self.force_reply = Some(force);
        if !self.reply_markup.is_empty() {
            self.keyboard_markup(self.reply_markup.clone());
        }
    }

    pub(crate) fn keyboard(&mut self, text: String, columns: usize, request_contact: bool, request_location: bool) {
        self.keyboards.push(json!({
            "text": text,
            "request_contact": request_contact,
            "request_location": request_location,
        }));
        let mut markup = Map::new();
        markup.insert("keyboard".to_owned(), chunk(&self.keyboards, columns));
        markup.insert("one_time_keyboard".to_owned(), Value::Bool(true));
        markup.insert("resize_keyboard".to_owned(), Value::Bool(true));
        self.keyboard_markup(markup);
    }

    pub(crate) fn inline_button(&mut self, button: InlineButton) {
        self.buttons.push(Value::Object(button.button));
        let mut markup = Map::new();
        markup.insert("inline_keyboard".to_owned(), chunk(&self.buttons, button.columns));
        self.keyboard_markup(markup);
    }
}

/// PHP's `array_chunk`, with at least one column.
fn chunk(items: &[Value], columns: usize) -> Value {
    Value::Array(
        items
            .chunks(columns.max(1))
            .map(|row| Value::Array(row.to_vec()))
            .collect(),
    )
}

/// The builder methods of `HasSharedLogic`, for each message type with a `shared: Shared` field.
macro_rules! shared_methods {
    () => {
        /// The recipient's chat ID: `to`. It takes the place of the notifiable's route.
        #[must_use]
        pub fn to(mut self, chat_id: impl ::std::fmt::Display) -> Self {
            self.shared.set("chat_id", chat_id.to_string());
            self
        }

        /// The keyboard markup, as the Bot API's `reply_markup` object: `keyboardMarkup`.
        #[must_use]
        pub fn keyboard_markup(mut self, markup: ::serde_json::Map<String, ::serde_json::Value>) -> Self {
            self.shared.keyboard_markup(markup);
            self
        }

        /// Show the reply interface with the `inline_keyboard` or `keyboard` markup: `forceReply`.
        #[must_use]
        pub fn force_reply(mut self, force: bool) -> Self {
            self.shared.force_reply(force);
            self
        }

        /// Send without a parse mode: `normal`.
        #[must_use]
        pub fn normal(mut self) -> Self {
            self.shared.payload.remove("parse_mode");
            self
        }

        /// The parse mode: `parseMode`.
        #[must_use]
        pub fn parse_mode(mut self, mode: $crate::telegram::ParseMode) -> Self {
            self.shared.set("parse_mode", mode.as_str());
            self
        }

        /// Add a reply keyboard button in rows of `columns` buttons: `keyboard`.
        #[must_use]
        pub fn keyboard(
            mut self,
            text: impl Into<String>,
            columns: usize,
            request_contact: bool,
            request_location: bool,
        ) -> Self {
            self.shared
                .keyboard(text.into(), columns, request_contact, request_location);
            self
        }

        /// Add an inline button that opens a URL, two to a row: `button`.
        #[must_use]
        pub fn button(self, text: impl Into<String>, url: impl Into<String>) -> Self {
            self.inline_button($crate::telegram::InlineButton::url(text, url))
        }

        /// Add an inline button with callback data, two to a row: `buttonWithCallback`.
        #[must_use]
        pub fn button_with_callback(self, text: impl Into<String>, callback_data: impl Into<String>) -> Self {
            self.inline_button($crate::telegram::InlineButton::callback(text, callback_data))
        }

        /// Add an inline button that opens a Web App, two to a row: `buttonWithWebApp`.
        #[must_use]
        pub fn button_with_web_app(self, text: impl Into<String>, url: impl Into<String>) -> Self {
            self.inline_button($crate::telegram::InlineButton::web_app(text, url))
        }

        /// Add a disabled inline button, two to a row: `disabledButton`.
        #[must_use]
        pub fn disabled_button(self, text: impl Into<String>) -> Self {
            self.inline_button($crate::telegram::InlineButton::disabled(text))
        }

        /// Add an inline button with its columns, style, and icon: the full form of `button`,
        /// `buttonWithCallback`, `buttonWithWebApp`, and `disabledButton`.
        #[must_use]
        pub fn inline_button(mut self, button: $crate::telegram::InlineButton) -> Self {
            self.shared.inline_button(button);
            self
        }

        /// Send silently: `disableNotification`.
        #[must_use]
        pub fn disable_notification(mut self, disable: bool) -> Self {
            self.shared.set("disable_notification", disable);
            self
        }

        /// The forum topic: `messageThreadId`.
        #[must_use]
        pub fn message_thread_id(mut self, id: i64) -> Self {
            self.shared.set("message_thread_id", id);
            self
        }

        /// Protect the message from forwarding and saving: `protectContent`.
        #[must_use]
        pub fn protect_content(mut self, protect: bool) -> Self {
            self.shared.set("protect_content", protect);
            self
        }

        /// The reply parameters: `replyParameters`.
        #[must_use]
        pub fn reply_parameters(mut self, parameters: ::serde_json::Value) -> Self {
            self.shared.json_payload("reply_parameters", &parameters);
            self
        }

        /// Send with another bot's token: `token`.
        #[must_use]
        pub fn token(mut self, token: impl Into<String>) -> Self {
            self.shared.token = Some(token.into());
            self
        }

        /// Whether the message has its own token: `hasToken`.
        #[must_use]
        pub fn has_token(&self) -> bool {
            self.shared.token.is_some()
        }

        /// Merge other Bot API parameters into the request: `options`.
        #[must_use]
        pub fn options(mut self, options: ::serde_json::Map<String, ::serde_json::Value>) -> Self {
            self.shared.payload.extend(options);
            self
        }

        /// Send the message only when the condition holds: `sendWhen`.
        #[must_use]
        pub fn send_when(mut self, condition: bool) -> Self {
            self.shared.send_condition = Some(condition);
            self
        }

        /// Whether the message will be sent: `canSend`.
        #[must_use]
        pub fn can_send(&self) -> bool {
            self.shared.send_condition.unwrap_or(true)
        }

        /// Whether no chat ID was given: `toNotGiven`.
        #[must_use]
        pub fn to_not_given(&self) -> bool {
            !self.shared.payload.contains_key("chat_id")
        }
    };
}

pub(crate) use shared_methods;

/// A form value as PHP's `http_build_query` writes it: arrays as JSON, `true` as `1`, `false`
/// as `0`. `None` leaves the parameter out.
pub(crate) fn form_value(value: &Value) -> Option<String> {
    match value {
        Value::Null => None,
        Value::Bool(value) => Some(if *value { "1" } else { "0" }.to_owned()),
        Value::Number(number) => Some(number.to_string()),
        Value::String(text) => Some(text.clone()),
        Value::Array(_) | Value::Object(_) => Some(value.to_string()),
    }
}

//! `TelegramMessage`.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::ParseMode;
use super::shared::{Shared, shared_methods};

/// The most characters one message holds.
const DEFAULT_CHUNK_SIZE: usize = 4096;

/// A text message, sent with `sendMessage`: the PHP package's `TelegramMessage`.
///
/// The parse mode is legacy `Markdown` unless you choose another or call
/// [`normal`](Self::normal).
///
/// ```
/// use laravel_notification_channels::telegram::TelegramMessage;
///
/// let message = TelegramMessage::create("Hello there!")
///     .line("Your invoice has been *PAID*")
///     .button("View Invoice", "https://example.com/invoices/1");
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TelegramMessage {
    text: String,
    chunk_size: usize,
    pub(crate) shared: Shared,
}

impl Default for TelegramMessage {
    fn default() -> Self {
        Self::create("")
    }
}

impl From<&str> for TelegramMessage {
    fn from(content: &str) -> Self {
        Self::create(content)
    }
}

impl From<String> for TelegramMessage {
    fn from(content: String) -> Self {
        Self::create(content)
    }
}

impl TelegramMessage {
    /// A message with this text: `create`.
    #[must_use]
    pub fn create(content: impl Into<String>) -> Self {
        Self {
            text: content.into(),
            chunk_size: 0,
            shared: Shared::default(),
        }
        .parse_mode(ParseMode::Markdown)
    }

    /// Escape the MarkdownV2 special characters: `escapeMarkdown`.
    #[must_use]
    pub fn escape_markdown(content: &str) -> String {
        let mut escaped = String::with_capacity(content.len());
        for character in content.chars() {
            if "_*[]()~`>#+-=|{}.!".contains(character) {
                escaped.push('\\');
            }
            escaped.push(character);
        }
        escaped
    }

    /// Escape the characters legacy Markdown supports escaping (`_`, `*`, `` ` ``, `[`):
    /// `escapeLegacyMarkdown`.
    #[must_use]
    pub fn escape_legacy_markdown(content: &str) -> String {
        let mut escaped = String::with_capacity(content.len());
        for character in content.chars() {
            if "_*`[".contains(character) {
                escaped.push('\\');
            }
            escaped.push(character);
        }
        escaped
    }

    /// Replace the text: `content`.
    #[must_use]
    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.text = content.into();
        self
    }

    /// Append a line: `line`.
    #[must_use]
    pub fn line(mut self, content: impl AsRef<str>) -> Self {
        self.text.push_str(content.as_ref());
        self.text.push('\n');
        self
    }

    /// Append a line when the condition holds: `lineIf`.
    #[must_use]
    pub fn line_if(self, condition: bool, line: impl AsRef<str>) -> Self {
        if condition { self.line(line) } else { self }
    }

    /// Append a line, escaped for the current parse mode: `escapedLine`. Set the parse mode first.
    #[must_use]
    pub fn escaped_line(self, content: &str) -> Self {
        let escaped = match self.shared.payload.get("parse_mode").and_then(Value::as_str) {
            Some("MarkdownV2") => Self::escape_markdown(&content.replace('\\', "\\\\")),
            Some("Markdown") => Self::escape_legacy_markdown(content),
            _ => content.to_owned(),
        };
        self.line(escaped)
    }

    /// The text's formatting entities: `entities`.
    #[must_use]
    pub fn entities(mut self, entities: Value) -> Self {
        self.shared.json_payload("entities", &entities);
        self
    }

    /// The link preview options: `linkPreviewOptions`.
    #[must_use]
    pub fn link_preview_options(mut self, options: Value) -> Self {
        self.shared.json_payload("link_preview_options", &options);
        self
    }

    /// Split a long text into messages of at most `limit` characters (at most 4,096): `chunk`.
    #[must_use]
    pub fn chunk(mut self, limit: usize) -> Self {
        self.chunk_size = limit;
        self
    }

    /// Whether the text is split into several messages: `shouldChunk`.
    #[must_use]
    pub fn should_chunk(&self) -> bool {
        self.chunk_size > 0
    }

    /// A payload value, such as `text` or `chat_id`: `getPayloadValue`.
    #[must_use]
    pub fn get_payload_value(&self, key: &str) -> Option<Value> {
        if key == "text" {
            return Some(Value::String(self.text.clone()));
        }
        self.shared.payload.get(key).cloned()
    }

    /// The request parameters: `toArray`.
    #[must_use]
    pub fn to_array(&self) -> Map<String, Value> {
        let mut array = Map::new();
        array.insert("text".to_owned(), Value::String(self.text.clone()));
        array.extend(self.shared.payload.clone());
        array
    }

    /// The texts of the messages to send: the whole text, or its chunks.
    pub(crate) fn texts(&self) -> Vec<String> {
        if self.should_chunk() {
            chunk_strings(&self.text, self.chunk_size)
        } else {
            vec![self.text.clone()]
        }
    }

    shared_methods!();
}

/// Split text into chunks of at most `limit` characters, breaking at the last newline, then the
/// last space: `chunkStrings`.
fn chunk_strings(value: &str, limit: usize) -> Vec<String> {
    let limit = limit.min(DEFAULT_CHUNK_SIZE);
    let mut remaining: Vec<char> = value.chars().collect();
    if remaining.len() <= limit {
        return vec![value.to_owned()];
    }

    let mut chunks = Vec::new();
    while remaining.len() > limit {
        let slice = &remaining[..limit];
        let break_at = ['\n', ' '].iter().find_map(|delimiter| {
            slice
                .iter()
                .rposition(|character| character == delimiter)
                .filter(|&at| at > 0)
        });
        match break_at {
            None => {
                chunks.push(slice.iter().collect());
                remaining = remaining[limit..].to_vec();
            }
            Some(at) => {
                chunks.push(remaining[..at].iter().collect());
                remaining = remaining[at + 1..].to_vec();
            }
        }
    }
    chunks.push(remaining.into_iter().collect());
    chunks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunks_at_newlines_then_spaces() {
        assert_eq!(chunk_strings("aaa\nbbb ccc", 5), ["aaa", "bbb", "ccc"]);
        assert_eq!(chunk_strings("abcdefgh", 3), ["abc", "def", "gh"]);
        assert_eq!(chunk_strings("short", 4096), ["short"]);
    }

    #[test]
    fn escapes_like_php() {
        assert_eq!(TelegramMessage::escape_markdown("a_b.c!"), "a\\_b\\.c\\!");
        assert_eq!(TelegramMessage::escape_legacy_markdown("a_b*c.d"), "a\\_b\\*c.d");
    }
}

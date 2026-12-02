//! `TelegramFile` and `Enums\FileType`.

use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::ParseMode;
use super::shared::{Shared, shared_methods};

/// The kind of file, which picks the Bot API method (`sendPhoto`, `sendDocument`, …):
/// `Enums\FileType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileType {
    /// `document`.
    Document,
    /// `photo`.
    Photo,
    /// `audio`.
    Audio,
    /// `video`.
    Video,
    /// `animation`.
    Animation,
    /// `voice`.
    Voice,
    /// `video_note`.
    VideoNote,
    /// `sticker`.
    Sticker,
    /// `live_photo`.
    LivePhoto,
}

impl FileType {
    /// The Bot API parameter name, such as `video_note`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Document => "document",
            Self::Photo => "photo",
            Self::Audio => "audio",
            Self::Video => "video",
            Self::Animation => "animation",
            Self::Voice => "voice",
            Self::VideoNote => "video_note",
            Self::Sticker => "sticker",
            Self::LivePhoto => "live_photo",
        }
    }

    /// The Bot API method, such as `sendVideoNote`.
    #[must_use]
    pub fn method(self) -> String {
        let studly: String = self
            .as_str()
            .split('_')
            .map(|part| {
                let mut chars = part.chars();
                chars
                    .next()
                    .map(|first| first.to_uppercase().chain(chars).collect::<String>())
                    .unwrap_or_default()
            })
            .collect();
        format!("send{studly}")
    }

    const fn supports_captions(self) -> bool {
        !matches!(self, Self::VideoNote | Self::Sticker)
    }
}

/// A file to upload in a multipart request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Upload {
    pub(crate) name: String,
    pub(crate) contents: Vec<u8>,
    pub(crate) filename: String,
}

/// A photo, document, video, or other file: the PHP package's `TelegramFile`.
///
/// Pass a local path to upload the file, or a URL or Telegram file ID to send it by reference.
///
/// ```no_run
/// use laravel_notification_channels::telegram::TelegramFile;
///
/// # fn example() -> laravel::Result<()> {
/// let photo = TelegramFile::create("Your invoice")
///     .photo("https://example.com/invoice.png")?
///     .button("Download", "https://example.com/invoices/1.pdf");
/// # Ok(()) }
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TelegramFile {
    file_type: FileType,
    upload: Option<Upload>,
    pub(crate) shared: Shared,
}

impl Default for TelegramFile {
    fn default() -> Self {
        Self::create("")
    }
}

impl TelegramFile {
    /// A file with this caption: `create`.
    #[must_use]
    pub fn create(caption: impl Into<String>) -> Self {
        Self {
            file_type: FileType::Document,
            upload: None,
            shared: Shared::default(),
        }
        .content(caption)
        .parse_mode(ParseMode::Markdown)
    }

    /// The caption: `content`.
    #[must_use]
    pub fn content(mut self, caption: impl Into<String>) -> Self {
        self.shared.set("caption", caption.into());
        self
    }

    /// Attach a file: `file`. A readable local path is uploaded; a URL or a Telegram file ID is
    /// sent by reference.
    ///
    /// # Errors
    ///
    /// Fails when the value is neither a readable file, a URL, nor a file ID, as PHP's
    /// `invalidFileIdentifier`.
    pub fn file(mut self, file: &str, file_type: FileType) -> laravel::Result<Self> {
        self.file_type = file_type;
        let path = Path::new(file);
        if path.is_file() {
            let contents =
                std::fs::read(path).map_err(|_| laravel::Error::msg(format!("Failed to open file: {file}")))?;
            let filename = path
                .file_name()
                .map_or_else(|| "file".to_owned(), |name| name.to_string_lossy().into_owned());
            self.upload = Some(Upload {
                name: file_type.as_str().to_owned(),
                contents,
                filename,
            });
            return Ok(self);
        }
        if is_url(file) || is_file_id(file) {
            self.shared.set(file_type.as_str(), file);
            return Ok(self);
        }
        Err(invalid_identifier(file))
    }

    /// Upload file contents under a file name: `file($contents, $type, $filename)`.
    #[must_use]
    pub fn file_contents(
        mut self,
        contents: impl Into<Vec<u8>>,
        file_type: FileType,
        filename: impl Into<String>,
    ) -> Self {
        self.file_type = file_type;
        self.upload = Some(Upload {
            name: file_type.as_str().to_owned(),
            contents: contents.into(),
            filename: filename.into(),
        });
        self
    }

    /// Attach an existing Telegram file by its ID: `fileId`.
    ///
    /// # Errors
    ///
    /// Fails when the ID holds characters other than letters, digits, `_`, and `-`.
    pub fn file_id(mut self, file_id: &str, file_type: FileType) -> laravel::Result<Self> {
        if !is_file_id(file_id) {
            return Err(invalid_identifier(file_id));
        }
        self.file_type = file_type;
        self.shared.set(file_type.as_str(), file_id);
        Ok(self)
    }

    /// Attach a remote file by its URL: `url`.
    ///
    /// # Errors
    ///
    /// Fails when the value isn't a URL.
    pub fn url(mut self, url: &str, file_type: FileType) -> laravel::Result<Self> {
        if !is_url(url) {
            return Err(invalid_identifier(url));
        }
        self.file_type = file_type;
        self.shared.set(file_type.as_str(), url);
        Ok(self)
    }

    /// Attach a photo: `photo`.
    ///
    /// # Errors
    ///
    /// As [`file`](Self::file).
    pub fn photo(self, file: &str) -> laravel::Result<Self> {
        self.file(file, FileType::Photo)
    }

    /// Attach an audio file: `audio`.
    ///
    /// # Errors
    ///
    /// As [`file`](Self::file).
    pub fn audio(self, file: &str) -> laravel::Result<Self> {
        self.file(file, FileType::Audio)
    }

    /// Attach a document: `document`.
    ///
    /// # Errors
    ///
    /// As [`file`](Self::file).
    pub fn document(self, file: &str) -> laravel::Result<Self> {
        self.file(file, FileType::Document)
    }

    /// Attach a video: `video`.
    ///
    /// # Errors
    ///
    /// As [`file`](Self::file).
    pub fn video(self, file: &str) -> laravel::Result<Self> {
        self.file(file, FileType::Video)
    }

    /// Attach a GIF or soundless video: `animation`.
    ///
    /// # Errors
    ///
    /// As [`file`](Self::file).
    pub fn animation(self, file: &str) -> laravel::Result<Self> {
        self.file(file, FileType::Animation)
    }

    /// Attach a voice message: `voice`.
    ///
    /// # Errors
    ///
    /// As [`file`](Self::file).
    pub fn voice(self, file: &str) -> laravel::Result<Self> {
        self.file(file, FileType::Voice)
    }

    /// Attach a video note: `videoNote`.
    ///
    /// # Errors
    ///
    /// As [`file`](Self::file).
    pub fn video_note(self, file: &str) -> laravel::Result<Self> {
        self.file(file, FileType::VideoNote)
    }

    /// Attach a sticker: `sticker`.
    ///
    /// # Errors
    ///
    /// As [`file`](Self::file).
    pub fn sticker(self, file: &str) -> laravel::Result<Self> {
        self.file(file, FileType::Sticker)
    }

    /// The file's kind.
    #[must_use]
    pub fn file_type(&self) -> FileType {
        self.file_type
    }

    /// Whether a file is uploaded: `hasFile`.
    #[must_use]
    pub fn has_file(&self) -> bool {
        self.upload.is_some()
    }

    /// A payload value, such as `caption` or `chat_id`: `getPayloadValue`.
    #[must_use]
    pub fn get_payload_value(&self, key: &str) -> Option<Value> {
        self.shared.payload.get(key).cloned()
    }

    /// The request parameters, without the uploaded file: `toArray`. The caption is left out for
    /// video notes and stickers.
    #[must_use]
    pub fn to_array(&self) -> Map<String, Value> {
        let mut payload = self.shared.payload.clone();
        if !self.file_type.supports_captions() {
            payload.remove("caption");
        }
        payload
    }

    pub(crate) fn upload(&self) -> Option<&Upload> {
        self.upload.as_ref()
    }

    shared_methods!();
}

fn invalid_identifier(file: &str) -> laravel::Error {
    laravel::Error::msg(format!(
        "The file identifier `{file}` is neither a readable file, a URL, nor a Telegram file ID."
    ))
}

fn is_file_id(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '_' || character == '-')
}

/// Roughly PHP's `FILTER_VALIDATE_URL`: a scheme, `://`, and a host.
fn is_url(value: &str) -> bool {
    value.split_once("://").is_some_and(|(scheme, rest)| {
        !scheme.is_empty()
            && scheme
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || "+-.".contains(character))
            && !rest.is_empty()
            && !rest.starts_with('/')
            && !value.contains(char::is_whitespace)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn methods_are_studly() {
        assert_eq!(FileType::VideoNote.method(), "sendVideoNote");
        assert_eq!(FileType::Photo.method(), "sendPhoto");
        assert_eq!(FileType::LivePhoto.method(), "sendLivePhoto");
    }
}

//! The `services.telegram` settings.

use laravel::config::Section;

/// The settings PHP reads from `config('services.telegram')`.
#[derive(Debug, Clone, Section)]
pub struct TelegramConfig {
    /// The bot token from @BotFather: `services.telegram.token`. A message's
    /// [`token`](crate::telegram::TelegramMessage::token) overrides it.
    #[env("TELEGRAM_BOT_TOKEN")]
    pub token: Option<String>,

    /// The Bot API's base URI, for a proxy or a local Bot API server: `services.telegram.base_uri`.
    #[env("TELEGRAM_API_BASE_URI", default = "https://api.telegram.org")]
    pub base_uri: String,
}

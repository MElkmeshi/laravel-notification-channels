//! The `twilio-notification-channel` config file's settings: `TwilioConfig`.

use laravel::config::Section;

/// The settings of `config/twilio-notification-channel.php`, read from the same environment
/// variables.
///
/// Authenticate with `TWILIO_ACCOUNT_SID` and `TWILIO_AUTH_TOKEN`, or with an API key as
/// `TWILIO_USERNAME` and `TWILIO_PASSWORD` plus `TWILIO_ACCOUNT_SID`.
#[derive(Debug, Clone, Section)]
pub struct TwilioConfig {
    /// Whether the channel sends anything: `enabled`.
    #[env("TWILIO_ENABLED", default = true)]
    pub enabled: bool,

    /// An API key SID, used with [`password`](Self::password) instead of the auth token:
    /// `username`.
    #[env("TWILIO_USERNAME")]
    pub username: Option<String>,

    /// The API key secret: `password`.
    #[env("TWILIO_PASSWORD")]
    pub password: Option<String>,

    /// The account's auth token: `auth_token`.
    #[env("TWILIO_AUTH_TOKEN")]
    pub auth_token: Option<String>,

    /// The account SID: `account_sid`.
    #[env("TWILIO_ACCOUNT_SID")]
    pub account_sid: Option<String>,

    /// The default sender number: `from`.
    #[env("TWILIO_FROM")]
    pub from: Option<String>,

    /// The alphanumeric sender ID, used for notifiables whose
    /// [`TwilioRoute`](crate::twilio::TwilioRoute) accepts one: `alphanumeric_sender`.
    #[env("TWILIO_ALPHA_SENDER")]
    pub alphanumeric_sender: Option<String>,

    /// Let Twilio shorten the links in text messages: `shorten_urls`.
    #[env("TWILIO_SHORTEN_URLS", default = false)]
    pub shorten_urls: bool,

    /// The default Messaging Service SID: `sms_service_sid`.
    #[env("TWILIO_SMS_SERVICE_SID")]
    pub sms_service_sid: Option<String>,

    /// Send every message and call to this number instead, for development and staging:
    /// `debug_to`.
    #[env("TWILIO_DEBUG_TO")]
    pub debug_to: Option<String>,

    /// Twilio error codes that are swallowed instead of failing the send, or `"*"` for all of
    /// them: `ignored_error_codes`. The defaults are PHP's: an unverified number (21608), an
    /// invalid number (21211), a number that isn't mobile (21614), and a region that isn't
    /// enabled (21408).
    #[section(default = vec!["21608".to_owned(), "21211".to_owned(), "21614".to_owned(), "21408".to_owned()])]
    pub ignored_error_codes: Vec<String>,
}

impl TwilioConfig {
    /// Whether the username and password authenticate: `usingUsernamePasswordAuth`.
    #[must_use]
    pub fn using_username_password_auth(&self) -> bool {
        self.username.is_some() && self.password.is_some() && self.account_sid.is_some()
    }

    /// Whether the auth token authenticates: `usingTokenAuth`.
    #[must_use]
    pub fn using_token_auth(&self) -> bool {
        self.auth_token.is_some() && self.account_sid.is_some()
    }

    /// Whether errors with this Twilio code are swallowed: `isIgnoredErrorCode`.
    #[must_use]
    pub fn is_ignored_error_code(&self, code: i64) -> bool {
        self.ignored_error_codes
            .iter()
            .any(|ignored| ignored == "*" || ignored.parse::<i64>().ok() == Some(code))
    }
}

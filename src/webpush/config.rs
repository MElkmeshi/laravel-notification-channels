//! The `webpush` config file's settings.

use laravel::config::Section;

/// The settings of `config/webpush.php`, read from the same environment variables.
///
/// The VAPID keys authenticate your server with the push services. Generate them once with
/// `cargo run -- webpush:vapid` and keep them: subscriptions made with one public key don't accept
/// messages signed with another.
#[derive(Debug, Clone, Section)]
pub struct WebPushConfig {
    /// A `mailto:` address or a URL the push services may contact you at. `vapid.subject`. Without
    /// it, the application's URL (`APP_URL`) is used, as in PHP.
    #[env("VAPID_SUBJECT")]
    pub vapid_subject: Option<String>,

    /// The public VAPID key, URL-safe base64 of the uncompressed P-256 point. `vapid.public_key`.
    #[env("VAPID_PUBLIC_KEY")]
    pub vapid_public_key: Option<String>,

    /// The private VAPID key, URL-safe base64 of the 32-byte P-256 scalar. `vapid.private_key`.
    #[env("VAPID_PRIVATE_KEY")]
    pub vapid_private_key: Option<String>,
}

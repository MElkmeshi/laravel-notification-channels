//! VAPID keys: `Minishlink\WebPush\VAPID`.

use base64ct::{Base64UrlUnpadded, Encoding as _};
use web_push_native::jwt_simple::algorithms::{ECDSAP256PublicKeyLike as _, ES256KeyPair};

/// A pair of VAPID keys, URL-safe base64 without padding, as `VAPID::createVapidKeys` returns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VapidKeys {
    /// `VAPID_PUBLIC_KEY`: the uncompressed P-256 point (65 bytes). The browser's
    /// `pushManager.subscribe` takes it as `applicationServerKey`.
    pub public_key: String,
    /// `VAPID_PRIVATE_KEY`: the P-256 scalar (32 bytes). Keep it secret.
    pub private_key: String,
}

/// Generate a new pair of VAPID keys: `VAPID::createVapidKeys`.
#[must_use]
pub fn create_vapid_keys() -> VapidKeys {
    let pair = ES256KeyPair::generate();
    VapidKeys {
        public_key: Base64UrlUnpadded::encode_string(&pair.public_key().public_key().to_bytes_uncompressed()),
        private_key: Base64UrlUnpadded::encode_string(&pair.to_bytes()),
    }
}

/// The key pair from a private key in the `VAPID_PRIVATE_KEY` format.
pub(crate) fn key_pair(private_key: &str) -> laravel::Result<ES256KeyPair> {
    let bytes = Base64UrlUnpadded::decode_vec(private_key.trim_end_matches('='))
        .map_err(|_| laravel::Error::msg("VAPID_PRIVATE_KEY isn't URL-safe base64"))?;
    ES256KeyPair::from_bytes(&bytes)
        .map_err(|error| laravel::Error::msg(format!("VAPID_PRIVATE_KEY is invalid: {error}")))
}

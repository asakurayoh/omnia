//! Random tokens that other programs send back, like those of an AI assistant. They are too long to guess, so a fast
//! hash is enough to keep them, and finds their row; `laravel::hash` is for what people type.

use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use laravel::str;
use sha2::{Digest, Sha256};

const LENGTH: usize = 48;

pub fn random() -> String {
    str::random(LENGTH)
}

/// The SHA-256 hash of `text`, in the Base64 of web addresses, as PKCE writes it too.
pub fn hashed(text: &str) -> String {
    BASE64_URL_SAFE_NO_PAD.encode(Sha256::digest(text))
}

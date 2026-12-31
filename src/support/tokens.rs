//! The secrets of the links sent by email. The database only keeps their hash.

use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use laravel::str;
use sha2::{Digest, Sha256};

pub fn new() -> String {
    str::random(40)
}

/// Fast on purpose: a random token can't be guessed, unlike a password.
pub fn hash(token: &str) -> String {
    BASE64_URL_SAFE_NO_PAD.encode(Sha256::digest(token))
}

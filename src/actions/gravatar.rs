//! The picture that gravatar.com has for a user. The server asks for it and passes it on, so that Gravatar learns
//! nothing of the user but the hash of their email address: neither their network address nor their browser. Nothing is
//! asked before the user selects Gravatar on their profile, and nothing is kept.

use std::fmt::Write;

use image::ImageFormat;
use laravel::prelude::*;
use laravel::task;
use laravel::time::Span;
use sha2::{Digest, Sha256};

use crate::models::User;
use crate::support::downloads::{self, Refused};

const TIMEOUT_SECONDS: i64 = 5;

/// Far more than a picture of [`SIZE`] takes.
const MAX_BYTES: usize = 1024 * 1024;

/// In pixels: the preview on the profile is 112 px wide, on screens of density 2 or so.
const SIZE: u32 = 256;

/// A picture, with the type its content says it has.
#[derive(Debug, PartialEq, Eq)]
pub struct Gravatar {
    pub contents: Vec<u8>,
    pub content_type: &'static str,
}

/// Where the pages get the picture. It changes with the email address, so that browsers never show the picture they
/// keep of another one.
pub fn address(user: &User) -> String {
    let version = &hash(&user.email)[..12];

    format!("/profile/gravatar?v={version}")
}

/// The picture for `email`, or `None` when there is none or it can't be used.
pub async fn picture(email: &str) -> Option<Gravatar> {
    // `d=404` tells a missing picture from one, and `r=g` leaves out those not fit for everyone.
    let url = format!("https://gravatar.com/avatar/{}?s={SIZE}&d=404&r=g", hash(email));

    within(TIMEOUT_SECONDS.seconds(), downloads::get(&url, MAX_BYTES)).await
}

async fn within(limit: Span, download: impl Future<Output = Result<Vec<u8>, Refused>>) -> Option<Gravatar> {
    let contents = task::timeout(limit, download).await.ok()?.ok()?;
    let format = image::guess_format(&contents).ok()?;
    let is_accepted = matches!(format, ImageFormat::Jpeg | ImageFormat::Png | ImageFormat::WebP);

    is_accepted.then(|| Gravatar {
        contents,
        content_type: format.to_mime_type(),
    })
}

/// How Gravatar names an email address: the SHA-256 hash, in hexadecimal, of it trimmed and in lowercase.
fn hash(email: &str) -> String {
    Sha256::digest(email.trim().to_lowercase())
        .iter()
        .fold(String::new(), |mut hash, byte| {
            let _ = write!(hash, "{byte:02x}");
            hash
        })
}

#[cfg(test)]
mod tests {
    use std::future;

    use laravel::prelude::*;

    use super::{hash, within};

    #[test]
    fn an_address_is_hashed_trimmed_and_in_lowercase() {
        let expected = "973dfe463ec85785f5f95af5ba3906eedb2d931c24e69824a89ea65dba4e813b";

        assert_eq!(hash("test@example.com"), expected);
        assert_eq!(hash(" Test@Example.COM "), expected);
    }

    #[tokio::test]
    async fn an_answer_that_takes_too_long_gives_no_picture() {
        assert_eq!(within(10.milliseconds(), future::pending()).await, None);
    }
}

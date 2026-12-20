//! One-time sign-in codes sent by email.
//!
//! A code is 6 characters, kept hashed in the cache for 10 minutes, and works once. Sending is throttled per address
//! (1 a minute, 5 an hour), and 5 wrong codes for an address discard its code. Unknown addresses get no email, but
//! are throttled the same way, so the responses never reveal which accounts exist.

use std::time::Duration;

use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::{cache, hash, mail};

use crate::mail::{LOGIN_CODE_MINUTES, LoginCode};
use crate::models::{Setting, User};
use crate::support::codes;

const CODE_LENGTH: usize = 6;

const SENDS_PER_MINUTE: Limit = Limit::per_minute(1);
const SENDS_PER_HOUR: Limit = Limit::per_hour(5);

/// Wrong codes allowed for an address before its code is discarded.
const WRONG_CODES: Limit = Limit::per_hour(5);

/// Why a code didn't sign the user in.
#[derive(Debug, PartialEq, Eq)]
pub enum Rejected {
    /// Wrong, expired or already used.
    Invalid,
    /// Too many wrong codes: the code is gone, and a new one is needed.
    TooManyAttempts,
}

/// Email a new code to `email` if it belongs to a user and the address may receive one now.
pub async fn send(email: &str) -> laravel::Result<()> {
    if rate_limit::attempt(&sends_key(email, "minute"), SENDS_PER_MINUTE)
        .await?
        .is_err()
        || rate_limit::attempt(&sends_key(email, "hour"), SENDS_PER_HOUR)
            .await?
            .is_err()
    {
        return Ok(());
    }

    // Hash before looking the address up, so known and unknown addresses take as long...
    let code = codes::generate(CODE_LENGTH);
    let hashed = hash::make(&code).await?;

    if User::first_where(User::email.eq(email)).await?.is_none() {
        return Ok(());
    }

    remember(email, hashed.as_str()).await?;

    let locale = Setting::current().await?.locale;
    mail::to(email).queue(LoginCode::new(&code, locale)).await?;

    Ok(())
}

/// A new code for `email`, replacing the one sent, without email or throttling: for the local dev toolbar.
pub async fn issue(email: &str) -> laravel::Result<String> {
    let code = codes::generate(CODE_LENGTH);
    let hashed = hash::make(&code).await?;
    remember(email, hashed.as_str()).await?;

    Ok(code)
}

/// Keep `hashed` as the code of `email`, with a clean slate of wrong attempts.
async fn remember(email: &str, hashed: &str) -> laravel::Result<()> {
    cache::put(&code_key(email), hashed, i64::from(LOGIN_CODE_MINUTES).minutes()).await?;
    rate_limit::clear(&wrong_codes_key(email)).await
}

/// How long until `email` may ask for another code.
pub async fn available_in(email: &str) -> laravel::Result<Duration> {
    let mut wait = Duration::ZERO;

    for (key, limit) in [
        (sends_key(email, "minute"), SENDS_PER_MINUTE),
        (sends_key(email, "hour"), SENDS_PER_HOUR),
    ] {
        if let Err(throttled) = rate_limit::check(&key, limit).await? {
            wait = wait.max(throttled.retry_after().into());
        }
    }

    Ok(wait)
}

/// Use `code` to sign in as `email`. The code works once.
pub async fn redeem(email: &str, code: &str) -> laravel::Result<Result<User, Rejected>> {
    let wrong_codes = wrong_codes_key(email);

    if rate_limit::check(&wrong_codes, WRONG_CODES).await?.is_err() {
        cache::forget(&code_key(email)).await?;

        return Ok(Err(Rejected::TooManyAttempts));
    }

    let stored: Option<String> = cache::get(&code_key(email)).await?;
    let matches = match &stored {
        Some(hashed) => hash::check(codes::normalize(code), hashed).await,
        None => false,
    };

    // Taking the code out of the cache settles a race between two requests with the same code...
    if !matches || cache::pull::<String>(&code_key(email)).await?.is_none() {
        rate_limit::hit(&wrong_codes, WRONG_CODES).await?;

        return Ok(Err(Rejected::Invalid));
    }

    rate_limit::clear(&wrong_codes).await?;

    Ok(User::first_where(User::email.eq(email)).await?.ok_or(Rejected::Invalid))
}

fn code_key(email: &str) -> String {
    format!("login-code:{email}")
}

fn sends_key(email: &str, window: &str) -> String {
    format!("login-code-sends:{window}:{email}")
}

fn wrong_codes_key(email: &str) -> String {
    format!("login-code-failures:{email}")
}

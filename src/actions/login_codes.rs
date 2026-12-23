//! One-time sign-in codes sent by email.
//!
//! A code is 6 characters, kept hashed in the cache for 10 minutes, and works once. Sending is throttled per email
//! address (1 a minute, 5 an hour) and per network address (30 an hour, against address scanning), and 5 wrong codes
//! for an address discard its code. Unknown addresses get no email, but are throttled the same way, so the responses
//! never reveal which accounts exist.

use std::net::IpAddr;
use std::time::Duration;

use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::{cache, hash, mail};

use crate::actions::security_log::{self, Method, Reason};
use crate::mail::{LOGIN_CODE_MINUTES, LoginCode};
use crate::models::{Setting, User};
use crate::support::codes;
use crate::support::network::network;

const CODE_LENGTH: usize = 6;

const SENDS_PER_MINUTE: Limit = Limit::per_minute(1);
const SENDS_PER_HOUR: Limit = Limit::per_hour(5);

/// Code requests allowed per network address, whatever the email, against address scanning.
const REQUESTS_PER_ADDRESS: Limit = Limit::per_hour(30);

/// Wrong codes allowed for an address before its code is discarded.
const WRONG_CODES: Limit = Limit::per_hour(5);

/// Why a code wasn't sent, or didn't sign the user in.
#[derive(Debug, PartialEq, Eq)]
pub enum Rejected {
    /// Wrong, expired or already used.
    Invalid,
    /// Too many wrong codes: the code is gone, and a new one is needed. Or, when asking for a code, too many requests
    /// from this network address.
    TooManyAttempts,
}

/// Email a new code to `email` if it belongs to a user and the address may receive one now. Only `ip` asking too often
/// is rejected, so the answer never reveals which accounts exist.
pub async fn send(ip: IpAddr, email: &str) -> laravel::Result<Result<(), Rejected>> {
    if rate_limit::attempt(&format!("login-code-requests:{}", network(ip)), REQUESTS_PER_ADDRESS)
        .await?
        .is_err()
    {
        return Ok(Err(Rejected::TooManyAttempts));
    }

    if rate_limit::attempt(&sends_key(email, "minute"), SENDS_PER_MINUTE)
        .await?
        .is_err()
        || rate_limit::attempt(&sends_key(email, "hour"), SENDS_PER_HOUR)
            .await?
            .is_err()
    {
        return Ok(Ok(()));
    }

    // Hash before looking the address up, so known and unknown addresses take as long...
    let code = codes::generate(CODE_LENGTH);
    let hashed = hash::make(&code).await?;

    if User::find_by_email(email).await?.is_none() {
        return Ok(Ok(()));
    }

    remember(email, hashed.as_str()).await?;

    let locale = Setting::current().await?.locale;
    mail::to(email).queue(LoginCode::new(&code, locale)).await?;

    Ok(Ok(()))
}

/// A new code for `email`, replacing the one sent, without email or throttling: for the local dev toolbar. None if
/// the address belongs to no user.
pub async fn issue(email: &str) -> laravel::Result<Option<String>> {
    if User::find_by_email(email).await?.is_none() {
        return Ok(None);
    }

    let code = codes::generate(CODE_LENGTH);
    let hashed = hash::make(&code).await?;
    remember(email, hashed.as_str()).await?;

    Ok(Some(code))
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

/// Use `code` to sign in as `email`, from `ip`. The code works once.
pub async fn redeem(ip: IpAddr, email: &str, code: &str) -> laravel::Result<Result<User, Rejected>> {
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
        security_log::sign_in_refused(Some(email), Method::Code, Reason::CodeInvalid, ip).await?;

        return Ok(Err(Rejected::Invalid));
    }

    rate_limit::clear(&wrong_codes).await?;

    let Some(user) = User::find_by_email(email).await? else {
        return Ok(Err(Rejected::Invalid));
    };
    security_log::signed_in(&user, Method::Code, ip).await?;

    Ok(Ok(user))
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

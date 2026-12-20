//! Changing a user's email. The change waits until a link emailed to the new address is used, and the old address
//! is warned. A user has one pending change at most: a new request replaces it.
//!
//! The link is signed, expires after an hour, and carries a random token that the cache keeps only hashed; using the
//! link takes the token out of the cache, so it works once. Confirming signs the user out everywhere and unlinks their
//! Google account, which belonged to the old address.

use laravel::db::{self, col};
use laravel::model::update;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::str::Ulid;
use laravel::{cache, hash, mail, str, url};
use serde::{Deserialize, Serialize};

use crate::http::handlers::email_confirmations;
use crate::mail::{CONFIRM_EMAIL_CHANGE_MINUTES, ConfirmEmailChange, EmailChangeRequested};
use crate::models::{Setting, User};

const TOKEN_LENGTH: usize = 40;

/// Requests per user, since each one emails an address of their choosing.
const REQUESTS: Limit = Limit::per_hour(5);

/// Why a link doesn't change the email.
#[derive(Debug, PartialEq, Eq)]
pub enum Rejected {
    /// Tampered with, expired, cancelled, replaced by a newer request or already used.
    Invalid,
    /// Another user took the new address in the meantime.
    Taken,
}

#[derive(Debug)]
pub struct TooManyRequests;

#[derive(Serialize, Deserialize)]
struct Pending {
    email: String,
    hashed_token: String,
}

/// Ask to change the email of `user` to `email`: email a confirmation link to the new address and a warning to the
/// old one.
pub async fn request(user: &User, email: &str) -> laravel::Result<Result<(), TooManyRequests>> {
    if rate_limit::attempt(&requests_key(&user.id), REQUESTS).await?.is_err() {
        return Ok(Err(TooManyRequests));
    }

    let token = str::random(TOKEN_LENGTH);
    let pending = Pending {
        email: email.to_owned(),
        hashed_token: hash::make(&token).await?.as_str().to_owned(),
    };
    cache::put(&pending_key(&user.id), &pending, link_lifetime()).await?;

    let link = url::temporary_signed_route(email_confirmations::create, link_lifetime(), (&user.id, &token))?;
    let locale = Setting::current().await?.locale;
    mail::to(email).queue(ConfirmEmailChange::new(&link, locale)).await?;
    mail::to(&user.email)
        .queue(EmailChangeRequested::new(email, locale))
        .await?;

    Ok(Ok(()))
}

/// The address `user` asked to change to, until it's confirmed, cancelled or expired.
pub async fn pending(user: &User) -> laravel::Result<Option<String>> {
    Ok(cache::get::<Pending>(&pending_key(&user.id))
        .await?
        .map(|pending| pending.email))
}

pub async fn cancel(user: &User) -> laravel::Result<()> {
    cache::forget(&pending_key(&user.id)).await?;

    Ok(())
}

/// The user the link of `user` and `token` is for, and the address it would change to, without using the link.
pub async fn check(user: &Ulid, token: &str) -> laravel::Result<Result<(User, String), Rejected>> {
    Ok(find(user, token).await?.map(|(user, pending)| (user, pending.email)))
}

/// Use the link of `user` and `token`: change the email, unlink Google and end every session of the user.
pub async fn confirm(user: &Ulid, token: &str) -> laravel::Result<Result<User, Rejected>> {
    let (mut user, pending) = match find(user, token).await? {
        Ok(found) => found,
        Err(rejected) => return Ok(Err(rejected)),
    };

    // Taking the change out of the cache settles a race with another use of the link, or with a newer request,
    // which goes back...
    match cache::pull::<Pending>(&pending_key(&user.id)).await? {
        Some(pulled) if pulled.hashed_token == pending.hashed_token => {}
        Some(newer) => {
            cache::put(&pending_key(&user.id), &newer, link_lifetime()).await?;

            return Ok(Err(Rejected::Invalid));
        }
        None => return Ok(Err(Rejected::Invalid)),
    }

    db::transaction(async move |_| {
        update!(user {
            email: &pending.email,
            email_verified_at: laravel::now(),
            provider: None,
            provider_id: None,
            remember_token: None,
        })
        .await?;

        // Only the database session driver keeps sessions where they can be ended...
        db::table("sessions")
            .filter(col("user_id").eq(user.id))
            .delete()
            .await?;

        Ok(Ok(user))
    })
    .await
}

/// The user and their pending change, if `token` is its token and its address is still free.
async fn find(user: &Ulid, token: &str) -> laravel::Result<Result<(User, Pending), Rejected>> {
    let Some(pending) = cache::get::<Pending>(&pending_key(user)).await? else {
        return Ok(Err(Rejected::Invalid));
    };

    if !hash::check(token, &pending.hashed_token).await {
        return Ok(Err(Rejected::Invalid));
    }

    if User::find_by_email(&pending.email)
        .await?
        .is_some_and(|owner| owner.id != *user)
    {
        return Ok(Err(Rejected::Taken));
    }

    let Some(user) = User::find(*user).await? else {
        return Ok(Err(Rejected::Invalid));
    };

    Ok(Ok((user, pending)))
}

fn link_lifetime() -> laravel::time::Span {
    i64::from(CONFIRM_EMAIL_CHANGE_MINUTES).minutes()
}

fn pending_key(user: &Ulid) -> String {
    format!("email-change:{user}")
}

fn requests_key(user: &Ulid) -> String {
    format!("email-change-requests:{user}")
}

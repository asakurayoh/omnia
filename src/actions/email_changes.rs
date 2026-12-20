//! Changing a user's email. The change waits until a link emailed to the new address is used, and the old address
//! gets a warning with a link to undo it.
//!
//! - A user has one pending change at most: a new request replaces it. Its link is signed, expires after an hour, and
//!   carries a random token that the cache keeps only hashed, and it works once.
//! - Each request also gets a reversion, kept for a week, that puts back the address it changed from. Reverting drops
//!   that reversion and the newer ones, but keeps the older ones: someone who took over the account and changed the
//!   email again can't void the link its owner received.
//! - Confirming or reverting signs the user out everywhere and unlinks their Google account, which may belong to
//!   whoever controlled the other address.
//!
//! Every change of this state happens under a lock per user, so that two requests never interleave.

use std::future::Future;

use laravel::db::{self, col};
use laravel::model::update;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::str::Ulid;
use laravel::time::{Dates, Span, Timestamp};
use laravel::{cache, hash, mail, str, url};
use serde::{Deserialize, Serialize};

use crate::http::handlers::{email_confirmations, email_reversions};
use crate::mail::{CONFIRM_EMAIL_CHANGE_MINUTES, ConfirmEmailChange, EmailChangeRequested, REVERT_EMAIL_CHANGE_DAYS};
use crate::models::{Setting, User};

const TOKEN_LENGTH: usize = 40;

/// Requests per user, since each one emails an address of their choosing.
const REQUESTS: Limit = Limit::per_hour(5);

/// Why a link doesn't change the email.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Rejected {
    /// Tampered with, expired, cancelled, replaced or already used.
    Invalid,
    /// Another user has the address the link would set.
    Taken,
}

/// Why a request sent nothing.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    TooManyRequests,
    /// The user changed since the request signed them in, such as by a reversion that ended their sessions.
    Stale,
}

#[derive(Serialize, Deserialize)]
struct Pending {
    email: String,
    hashed_token: String,
}

#[derive(Serialize, Deserialize)]
struct Reversion {
    id: String,
    /// The address the request changed from, which reverting puts back.
    email: String,
    hashed_token: String,
    created_at: Timestamp,
}

/// Ask to change the email of `user` to `email`: email a confirmation link to the new address, and a warning with a
/// link to undo it to the old one.
pub async fn request(user: &User, email: &str) -> laravel::Result<Result<(), Refused>> {
    if rate_limit::attempt(&requests_key(&user.id), REQUESTS).await?.is_err() {
        return Ok(Err(Refused::TooManyRequests));
    }

    let confirm_token = str::random(TOKEN_LENGTH);
    let pending = Pending {
        email: email.to_owned(),
        hashed_token: hash::make(&confirm_token).await?.as_str().to_owned(),
    };
    let reversion_id = str::ulid().to_string();
    let revert_token = str::random(TOKEN_LENGTH);
    let hashed_revert_token = hash::make(&revert_token).await?.as_str().to_owned();

    let confirm_link = url::temporary_signed_route(
        email_confirmations::create,
        confirm_lifetime(),
        (&user.id, &confirm_token),
    )?;
    let revert_link = url::temporary_signed_route(
        email_reversions::create,
        revert_lifetime(),
        (&user.id, &reversion_id, &revert_token),
    )?;

    let current = exclusively(&user.id, async || {
        // A request already under way when a reversion ended the sessions of its user must not go through...
        let Some(current) = User::find(user.id)
            .await?
            .filter(|current| current.updated_at == user.updated_at)
        else {
            return Ok(None);
        };

        cache::put(&pending_key(&user.id), &pending, confirm_lifetime()).await?;

        let mut reversions = reversions(&user.id).await?;
        reversions.push(Reversion {
            id: reversion_id,
            email: current.email.clone(),
            hashed_token: hashed_revert_token,
            created_at: laravel::now().into(),
        });
        cache::put(&reversions_key(&user.id), &reversions, revert_lifetime()).await?;

        Ok(Some(current))
    })
    .await?;

    let Some(current) = current else {
        return Ok(Err(Refused::Stale));
    };

    let locale = Setting::current().await?.locale;
    mail::to(email)
        .queue(ConfirmEmailChange::new(&confirm_link, locale))
        .await?;
    mail::to(&current.email)
        .queue(EmailChangeRequested::new(email, &revert_link, locale))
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
    exclusively(&user.id, async || cache::forget(&pending_key(&user.id)).await.map(drop)).await
}

/// The user the confirmation link of `user` and `token` is for, and the address it would set, without using it.
pub async fn check(user: &Ulid, token: &str) -> laravel::Result<Result<(User, String), Rejected>> {
    Ok(find_pending(user, token)
        .await?
        .map(|(user, pending)| (user, pending.email)))
}

/// Use the confirmation link of `user` and `token`: change the email, then sign the user out everywhere.
pub async fn confirm(user: &Ulid, token: &str) -> laravel::Result<Result<User, Rejected>> {
    exclusively(user, async || {
        let (owner, pending) = match find_pending(user, token).await? {
            Ok(found) => found,
            Err(rejected) => return Ok(Err(rejected)),
        };

        let changed = apply(owner, pending.email).await?;
        if changed.is_ok() {
            cache::forget(&pending_key(user)).await?;
        }

        Ok(changed)
    })
    .await
}

/// The user the reversion link of `user`, `reversion` and `token` is for, and the address it would put back, without
/// using it.
pub async fn check_reversion(
    user: &Ulid,
    reversion: &str,
    token: &str,
) -> laravel::Result<Result<(User, String), Rejected>> {
    Ok(find_reversion(user, reversion, token)
        .await?
        .map(|(user, index, mut reversions)| (user, reversions.swap_remove(index).email)))
}

/// Use the reversion link of `user`, `reversion` and `token`: put back the address it changed from, drop the pending
/// change and the newer reversions, then sign the user out everywhere.
pub async fn revert(user: &Ulid, reversion: &str, token: &str) -> laravel::Result<Result<User, Rejected>> {
    exclusively(user, async || {
        let (owner, index, mut reversions) = match find_reversion(user, reversion, token).await? {
            Ok(found) => found,
            Err(rejected) => return Ok(Err(rejected)),
        };

        let email = reversions[index].email.clone();
        let reverted = apply(owner, email).await?;
        if reverted.is_ok() {
            reversions.truncate(index);
            if reversions.is_empty() {
                cache::forget(&reversions_key(user)).await?;
            } else {
                cache::put(&reversions_key(user), &reversions, revert_lifetime()).await?;
            }
            cache::forget(&pending_key(user)).await?;
        }

        Ok(reverted)
    })
    .await
}

/// The user and their pending change, if `token` is its token and its address is free.
async fn find_pending(user: &Ulid, token: &str) -> laravel::Result<Result<(User, Pending), Rejected>> {
    let Some(pending) = cache::get::<Pending>(&pending_key(user)).await? else {
        return Ok(Err(Rejected::Invalid));
    };

    if !hash::check(token, &pending.hashed_token).await {
        return Ok(Err(Rejected::Invalid));
    }

    Ok(owner_of(user, &pending.email).await?.map(|user| (user, pending)))
}

/// The user, the position of the reversion and every reversion of the user, if `token` is the reversion's token and
/// its address is free.
async fn find_reversion(
    user: &Ulid,
    reversion: &str,
    token: &str,
) -> laravel::Result<Result<(User, usize, Vec<Reversion>), Rejected>> {
    let reversions = reversions(user).await?;
    let Some(index) = reversions.iter().position(|candidate| candidate.id == reversion) else {
        return Ok(Err(Rejected::Invalid));
    };

    if !hash::check(token, &reversions[index].hashed_token).await {
        return Ok(Err(Rejected::Invalid));
    }

    Ok(owner_of(user, &reversions[index].email)
        .await?
        .map(|user| (user, index, reversions)))
}

/// The user, if `email` is theirs or nobody's.
async fn owner_of(user: &Ulid, email: &str) -> laravel::Result<Result<User, Rejected>> {
    if User::find_by_email(email).await?.is_some_and(|owner| owner.id != *user) {
        return Ok(Err(Rejected::Taken));
    }

    Ok(User::find(*user).await?.ok_or(Rejected::Invalid))
}

/// Give `user` the address `email`, proven by the link, unlink their Google account and end all their sessions.
async fn apply(mut user: User, email: String) -> laravel::Result<Result<User, Rejected>> {
    let applied = db::transaction(async move |_| {
        update!(user {
            email: &email,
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

        Ok(user)
    })
    .await;

    match applied {
        Ok(user) => Ok(Ok(user)),
        // Another user took the address since it was checked...
        Err(error) if db::is_unique_violation(&error) => Ok(Err(Rejected::Taken)),
        Err(error) => Err(error),
    }
}

/// The reversions of `user` whose links haven't expired, oldest first.
async fn reversions(user: &Ulid) -> laravel::Result<Vec<Reversion>> {
    let reversions: Vec<Reversion> = cache::get(&reversions_key(user)).await?.unwrap_or_default();
    let oldest: Timestamp = laravel::now().minus(revert_lifetime()).into();

    Ok(reversions
        .into_iter()
        .filter(|reversion| reversion.created_at > oldest)
        .collect())
}

async fn exclusively<T, Work>(user: &Ulid, work: impl FnOnce() -> Work) -> laravel::Result<T>
where
    Work: Future<Output = laravel::Result<T>>,
{
    let lock = cache::lock(&format!("email-change-lock:{user}"), 30.seconds())?;

    lock.block(10.seconds()).get(work).await
}

fn confirm_lifetime() -> Span {
    i64::from(CONFIRM_EMAIL_CHANGE_MINUTES).minutes()
}

fn revert_lifetime() -> Span {
    i64::from(REVERT_EMAIL_CHANGE_DAYS).days()
}

fn pending_key(user: &Ulid) -> String {
    format!("email-change:{user}")
}

fn reversions_key(user: &Ulid) -> String {
    format!("email-change-reversions:{user}")
}

fn requests_key(user: &Ulid) -> String {
    format!("email-change-requests:{user}")
}

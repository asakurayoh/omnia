//! Changing a user's email. The change waits until a link emailed to the new address is used, and the old address
//! gets a warning with a link to undo it.
//!
//! Each request is an `EmailChange` row holding both links' tokens, hashed:
//!
//! - Its confirmation link works for an hour, once, and only for the latest request: a new request replaces it.
//! - Its reversion link puts back the address it changed from, for 3 days. Reverting voids that link and the newer
//!   ones, but keeps the older ones: someone who took over the account and changed the email again can't void the
//!   link its owner received.
//! - Confirming or reverting signs the user out everywhere, disconnects their AI assistants and unlinks their Google
//!   account, which may belong to whoever controlled the other address.
//!
//! Every write happens in a transaction that locks the user's row, so that two requests never interleave, and numbers
//! each request of a user in order (`sequence`), which the reversions follow.
//!
//! The `user:email` command changes an email at once instead, without links, for an owner who lost their inbox or
//! Google account. It signs them out, disconnects their assistants and unlinks Google the same way, and voids all their
//! links.

use laravel::db::{self, col};
use laravel::hash::PasswordHash;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::str::Ulid;
use laravel::time::{Dates, Span, Timestamp};
use laravel::{hash, mail, str, url};
use serde::Serialize;
use serde_json::json;
use spatie_activitylog::without_logging;

use crate::actions::activity_log::Entry;
use crate::actions::assistants;
use crate::http::handlers::{email_confirmations, email_reversions};
use crate::mail::{CONFIRM_EMAIL_CHANGE_MINUTES, ConfirmEmailChange, EmailChangeRequested, REVERT_EMAIL_CHANGE_DAYS};
use crate::models::{EmailChange, LogName, Setting, User};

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

/// Why the console didn't change an email.
#[derive(Debug, PartialEq, Eq)]
pub enum Unchanged {
    /// No user has the current address.
    UnknownUser,
    /// The user already has the new address.
    Same,
    /// Another user has the new address.
    Taken,
}

/// Why a request sent nothing.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    TooManyRequests,
    /// The user changed since the request signed them in, such as by a reversion that ended their sessions.
    Stale,
}

/// Ask to change the email of `user` to `email`: email a confirmation link to the new address, and a warning with a
/// link to undo it to the old one.
pub async fn request(user: &User, email: &str) -> laravel::Result<Result<(), Refused>> {
    if rate_limit::attempt(&requests_key(user.id), REQUESTS).await?.is_err() {
        return Ok(Err(Refused::TooManyRequests));
    }

    let confirm_token = str::random(TOKEN_LENGTH);
    let revert_token = str::random(TOKEN_LENGTH);
    let hashed_confirm_token = hash::make(&confirm_token).await?.as_str().to_owned();
    let hashed_revert_token = hash::make(&revert_token).await?.as_str().to_owned();

    let created = db::transaction(async |_| {
        // A request already under way when a reversion ended the sessions of its user must not go through...
        let Some(current) = User::lock(user.id)
            .await?
            .filter(|current| current.updated_at == user.updated_at)
        else {
            return Ok(None);
        };

        void_confirmations(user.id).await?;

        let last: Option<i32> = EmailChange::query()
            .filter(EmailChange::user_id.eq(user.id))
            .max(EmailChange::sequence)
            .await?;

        let change = create!(EmailChange {
            user_id: user.id,
            sequence: last.map_or(0, |last| last + 1),
            old_email: &current.email,
            new_email: email,
            hashed_confirm_token: &hashed_confirm_token,
            hashed_revert_token: &hashed_revert_token,
        })
        .await?;

        log_step("email_change_requested", &current, &current.email, email, None).await?;

        Ok(Some(change))
    })
    .await?;

    let Some(change) = created else {
        return Ok(Err(Refused::Stale));
    };

    let confirm_link = confirm_link(&change.id, &confirm_token)?;
    let revert_link = revert_link(&change.id, &revert_token)?;

    let locale = Setting::current().await?.locale;
    mail::to(email)
        .queue(ConfirmEmailChange::new(&confirm_link, locale))
        .await?;
    mail::to(&change.old_email)
        .queue(EmailChangeRequested::new(email, &revert_link, locale))
        .await?;

    Ok(Ok(()))
}

/// Delete the requests whose links have all expired, with the addresses they hold. The scheduler runs it daily.
pub async fn prune() -> laravel::Result<()> {
    EmailChange::query()
        .filter(EmailChange::created_at.le(revert_cutoff()))
        .delete()
        .await?;

    Ok(())
}

/// The address `user` asked to change to, until it's confirmed, cancelled or expired.
pub async fn pending(user: &User) -> laravel::Result<Option<String>> {
    Ok(EmailChange::first_where(
        EmailChange::user_id.eq(user.id)
            & EmailChange::hashed_confirm_token.is_not_null()
            & EmailChange::created_at.gt(confirm_cutoff()),
    )
    .await?
    .map(|change| change.new_email))
}

pub async fn cancel(user: &User) -> laravel::Result<()> {
    db::transaction(async |_| {
        User::lock(user.id).await?;
        let Some(new_email) = pending(user).await? else {
            return Ok(());
        };
        void_confirmations(user.id).await?;

        log_step("email_change_cancelled", user, &user.email, &new_email, None).await
    })
    .await
}

/// The user the confirmation link of `change` and `token` is for, and the address it would set, without using it.
pub async fn check(change: &Ulid, token: &str) -> laravel::Result<Result<(User, String), Rejected>> {
    Ok(find(change, token, Link::Confirm)
        .await?
        .map(|(user, change)| (user, change.new_email)))
}

/// The user the reversion link of `change` and `token` is for, and the address it would put back, without using it.
pub async fn check_reversion(change: &Ulid, token: &str) -> laravel::Result<Result<(User, String), Rejected>> {
    Ok(find(change, token, Link::Revert)
        .await?
        .map(|(user, change)| (user, change.old_email)))
}

/// Use the confirmation link of `change` and `token`: change the email, then sign the user out everywhere.
pub async fn confirm(change: &Ulid, token: &str) -> laravel::Result<Result<User, Rejected>> {
    use_link(change, token, Link::Confirm).await
}

/// Use the reversion link of `change` and `token`: put back the address it changed from, void the pending change and
/// the newer reversions, then sign the user out everywhere.
pub async fn revert(change: &Ulid, token: &str) -> laravel::Result<Result<User, Rejected>> {
    use_link(change, token, Link::Revert).await
}

/// The user whose address is `current`, if the console may give them `new`, without changing anything.
pub async fn check_replacement(current: &str, new: &str) -> laravel::Result<Result<User, Unchanged>> {
    let Some(user) = User::find_by_email(current).await? else {
        return Ok(Err(Unchanged::UnknownUser));
    };

    Ok(match refuse_replacement(&user, new).await? {
        Some(unchanged) => Err(unchanged),
        None => Ok(user),
    })
}

/// Give the user whose address is `current` the address `new` at once, without links: for an owner who lost their
/// inbox or Google account, by the console. Unlink their Google account, end all their sessions, and void all their
/// links, the "It wasn't me" ones included, since the lost inbox may hold one.
pub async fn replace(current: &str, new: &str) -> laravel::Result<Result<User, Unchanged>> {
    let Some(unlocked) = User::find_by_email(current).await? else {
        return Ok(Err(Unchanged::UnknownUser));
    };
    let password = unknown_password().await?;

    db::transaction(async |_| {
        let Some(user) = User::lock(unlocked.id).await?.filter(|user| user.email == current) else {
            return Ok(Err(Unchanged::UnknownUser));
        };

        if let Some(unchanged) = refuse_replacement(&user, new).await? {
            return Ok(Err(unchanged));
        }

        let google_unlinked = user.provider_id.is_some();
        let Ok(user) = apply(user, new, &password).await? else {
            return Ok(Err(Unchanged::Taken));
        };

        update!(EmailChange::query().filter(EmailChange::user_id.eq(user.id)) {
            hashed_confirm_token: None::<String>,
            hashed_revert_token: None::<String>,
        })
        .await?;

        // By whoever runs the command, not the user, who proved nothing...
        step("email_replaced", &user, current, new, Some(google_unlinked))
            .record()
            .await?;

        Ok(Ok(user))
    })
    .await
}

async fn refuse_replacement(user: &User, new: &str) -> laravel::Result<Option<Unchanged>> {
    if user.email == new {
        return Ok(Some(Unchanged::Same));
    }

    Ok(User::find_by_email(new).await?.map(|_| Unchanged::Taken))
}

#[derive(Clone, Copy)]
enum Link {
    Confirm,
    Revert,
}

async fn use_link(change: &Ulid, token: &str, link: Link) -> laravel::Result<Result<User, Rejected>> {
    let Some(unlocked) = EmailChange::find(*change).await? else {
        return Ok(Err(Rejected::Invalid));
    };
    let password = unknown_password().await?;

    db::transaction(async |_| {
        User::lock(unlocked.user_id).await?;

        // Read again under the lock, which another use of a link may have been holding...
        let (user, change) = match find(change, token, link).await? {
            Ok(found) => found,
            Err(rejected) => return Ok(Err(rejected)),
        };

        let email = match link {
            Link::Confirm => &change.new_email,
            Link::Revert => &change.old_email,
        };
        let (old_email, google_unlinked) = (user.email.clone(), user.provider_id.is_some());
        let applied = apply(user, email, &password).await?;
        let Ok(user) = &applied else {
            return Ok(applied);
        };

        let event = match link {
            Link::Confirm => "email_change_confirmed",
            Link::Revert => "email_change_reverted",
        };
        log_step(event, user, &old_email, email, Some(google_unlinked)).await?;

        void_confirmations(change.user_id).await?;

        if let Link::Revert = link {
            update!(EmailChange::query().filter(
                EmailChange::user_id.eq(change.user_id)
                    & EmailChange::sequence.ge(change.sequence)
                    & EmailChange::hashed_revert_token.is_not_null()
            ) {
                hashed_revert_token: None::<String>,
            })
            .await?;
        }

        Ok(applied)
    })
    .await
}

/// The user and the change, if `token` is the token of its `link`, the link hasn't expired, and the address it sets
/// is free.
async fn find(change: &Ulid, token: &str, link: Link) -> laravel::Result<Result<(User, EmailChange), Rejected>> {
    let Some(change) = EmailChange::find(*change).await? else {
        return Ok(Err(Rejected::Invalid));
    };

    let (hashed_token, cutoff, email) = match link {
        Link::Confirm => (&change.hashed_confirm_token, confirm_cutoff(), &change.new_email),
        Link::Revert => (&change.hashed_revert_token, revert_cutoff(), &change.old_email),
    };

    let Some(hashed_token) = hashed_token else {
        return Ok(Err(Rejected::Invalid));
    };

    if change.created_at <= cutoff || !hash::check(token, hashed_token).await {
        return Ok(Err(Rejected::Invalid));
    }

    if User::find_by_email(email)
        .await?
        .is_some_and(|owner| owner.id != change.user_id)
    {
        return Ok(Err(Rejected::Taken));
    }

    Ok(User::find(change.user_id)
        .await?
        .map(|user| (user, change))
        .ok_or(Rejected::Invalid))
}

/// The hash of a random text kept nowhere. Hashing is slow on purpose: make it before locking the user's row.
async fn unknown_password() -> laravel::Result<PasswordHash> {
    hash::make(str::random(TOKEN_LENGTH)).await
}

/// Give `user` the address `email`, which a link or the console vouches for, unlink their Google account and end all
/// their sessions, with a new `password` that nobody knows, and the access of their AI assistants.
async fn apply(mut user: User, email: &str, password: &PasswordHash) -> laravel::Result<Result<User, Rejected>> {
    // A savepoint, so that an address another user took at the last moment only undoes this...
    let applied = db::transaction(async move |_| {
        // The caller's own entry records this change, Google unlinking included...
        without_logging(async {
            update!(user {
                email: email,
                email_verified_at: laravel::now(),
                // No session or "remember me" cookie from before matches it, even one that a sign-in under way saves
                // after this...
                password: password.clone(),
                provider: None,
                provider_id: None,
                remember_token: None,
            })
            .await
        })
        .await?;

        // They no longer work, whatever the session driver: the database one can also delete them...
        db::table("sessions")
            .filter(col("user_id").eq(user.id))
            .delete()
            .await?;
        assistants::end_all(user.id).await?;

        Ok(user)
    })
    .await;

    match applied {
        Ok(user) => Ok(Ok(user)),
        Err(error) if db::is_unique_violation(&error) => Ok(Err(Rejected::Taken)),
        Err(error) => Err(error),
    }
}

/// Record a step of the change of `user` from `old_email` to `new_email` in the security log, and for a link that
/// changed the email, whether it unlinked their Google account. Each step is the user's, the links' too: using one
/// proves control of the address it was sent to.
async fn log_step(
    event: &str,
    user: &User,
    old_email: &str,
    new_email: &str,
    google_unlinked: Option<bool>,
) -> laravel::Result<()> {
    step(event, user, old_email, new_email, google_unlinked)
        .by(user)
        .record()
        .await
}

/// The security log entry of a step of the change of `user` from `old_email` to `new_email`, by whoever is acting.
fn step<'a>(event: &'a str, user: &User, old_email: &str, new_email: &str, google_unlinked: Option<bool>) -> Entry<'a> {
    let mut properties = json!({ "name": user.name, "old_email": old_email, "new_email": new_email });
    if let Some(unlinked) = google_unlinked {
        properties["google_unlinked"] = unlinked.into();
    }

    Entry::new(LogName::Security, event).about(user).with(properties)
}

/// Void the confirmation link of `user` that still works, the latest request's, if any: their pending change.
async fn void_confirmations(user: u64) -> laravel::Result<()> {
    update!(EmailChange::query().filter(
        EmailChange::user_id.eq(user) & EmailChange::hashed_confirm_token.is_not_null()
    ) {
        hashed_confirm_token: None::<String>,
    })
    .await?;

    Ok(())
}

/// The link emailed to the new address, which confirms the change.
pub fn confirm_link(change: &Ulid, token: &str) -> laravel::Result<String> {
    url::temporary_signed_route(email_confirmations::create, confirm_lifetime(), (change, token))
}

/// The link emailed to the old address, which undoes the change.
pub fn revert_link(change: &Ulid, token: &str) -> laravel::Result<String> {
    url::temporary_signed_route(email_reversions::create, revert_lifetime(), (change, token))
}

fn confirm_lifetime() -> Span {
    i64::from(CONFIRM_EMAIL_CHANGE_MINUTES).minutes()
}

fn revert_lifetime() -> Span {
    i64::from(REVERT_EMAIL_CHANGE_DAYS).days()
}

/// Requests made before this have a confirmation link that expired.
fn confirm_cutoff() -> Timestamp {
    laravel::now().minus(confirm_lifetime()).into()
}

/// Requests made before this have a reversion link that expired: nothing in them works anymore.
fn revert_cutoff() -> Timestamp {
    laravel::now().minus(revert_lifetime()).into()
}

fn requests_key(user: u64) -> String {
    format!("email-change-requests:{user}")
}

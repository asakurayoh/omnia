//! Changing the address that signs in: a request, a confirmation from the new address, then 3 days to undo it.

use std::time::Duration;

use laravel::model::{create, update};
use laravel::time::ToSpan;
use laravel::{db, mail};

use crate::actions::{sessions, sign_in};
use crate::jobs::SendEmailChange;
use crate::mail::{ConfirmNewAddress, EmailAddressChanged, EmailAddressTaken, EmailChangeRequested};
use crate::models::{EmailChange, Installation, User};
use crate::support::addresses::{CONFIRM_EMAIL, PROFILE, UNDO_EMAIL};
use crate::support::limits::{Limit, TooSoon, wait};
use crate::support::tokens;

const TIME_TO_CONFIRM: Duration = Duration::from_secs(24 * 3600);
const TIME_TO_UNDO: Duration = Duration::from_secs(3 * 24 * 3600);
const PER_ACCOUNT: [Limit; 1] = [(5, 3600)];

/// Record that someone wants another address, instead of the change that they were waiting for.
///
/// A job then writes to both addresses. Nothing here may depend on whether the new one already has an account, or the
/// answer would reveal it.
pub async fn request(user: &User, new_email: &str) -> laravel::Result<Result<EmailChange, TooSoon>> {
    let recorded = db::connection("postgres")?
        .transaction(async |_| {
            let user = locked(user.id).await?;
            let now = laravel::now().timestamp();
            EmailChange::query()
                .filter(EmailChange::created_at.lt(now - 24.hours()))
                .filter(EmailChange::undo_until.is_null() | EmailChange::undo_until.lt(now))
                .delete()
                .await?;

            let previous = EmailChange::query()
                .filter(EmailChange::user_id.eq(user.id))
                .latest(EmailChange::created_at)
                .limit(5)
                .pluck(EmailChange::created_at)
                .await?;
            let wait = wait(&previous, &PER_ACCOUNT);
            if !wait.is_zero() {
                return Ok(Err(TooSoon { wait }));
            }

            close_pending(user.id).await?;

            create!(EmailChange {
                user_id: user.id,
                old_email: &user.email,
                new_email: new_email,
                expires_at: now + TIME_TO_CONFIRM
            })
            .await
            .map(Ok)
        })
        .await?;

    if let Ok(change) = &recorded {
        SendEmailChange { change_id: change.id }.dispatch().await?;
    }

    Ok(recorded)
}

/// Write to both addresses: the new one gets the link to confirm, unless it already has an account.
pub async fn announce(change: EmailChange) -> laravel::Result<()> {
    let language = Installation::main_language().await?;

    db::connection("postgres")?
        .transaction(async |_| {
            let user = locked(change.user_id).await?;
            let Some(mut change) = EmailChange::find(change.id).await?.filter(EmailChange::is_pending) else {
                return Ok(());
            };

            let to_new_address = mail::to(&change.new_email).locale(language.code());
            if is_free(&change.new_email, &user).await? {
                let token = tokens::new();
                update!(change {
                    confirm_token_hash: tokens::hash(&token)
                })
                .await?;
                let url = format!("{}?token={token}", CONFIRM_EMAIL.url(language));
                to_new_address.queue(ConfirmNewAddress::new(url)).await?;
            } else {
                to_new_address.queue(EmailAddressTaken::new(&change.new_email)).await?;
            }

            mail::to(&user)
                .locale(language.code())
                .queue(EmailChangeRequested::new(&change.new_email, PROFILE.url(language)))
                .await
                .map(drop)
        })
        .await
}

pub async fn cancel(user: &User) -> laravel::Result<()> {
    db::connection("postgres")?
        .transaction(async |_| {
            locked(user.id).await?;

            close_pending(user.id).await
        })
        .await
}

/// The change that this link can confirm.
pub async fn to_confirm(token: &str) -> laravel::Result<Option<EmailChange>> {
    let change = EmailChange::query()
        .filter(EmailChange::confirm_token_hash.eq(tokens::hash(token)))
        .first()
        .await?;

    Ok(change.filter(EmailChange::is_pending))
}

/// The change that this link can undo.
pub async fn to_undo(token: &str) -> laravel::Result<Option<EmailChange>> {
    let change = EmailChange::query()
        .filter(EmailChange::undo_token_hash.eq(tokens::hash(token)))
        .first()
        .await?;

    Ok(change.filter(EmailChange::can_be_undone))
}

/// Make the new address the one that signs in, and tell whether it worked.
pub async fn confirm(token: &str) -> laravel::Result<bool> {
    let Some(change) = to_confirm(token).await? else {
        return Ok(false);
    };
    let language = Installation::main_language().await?;

    db::connection("postgres")?
        .transaction(async |_| {
            let mut user = locked(change.user_id).await?;
            // Read again, now that nobody else can change it...
            let Some(mut change) = to_confirm(token).await? else {
                return Ok(false);
            };
            lock_addresses([&user.email, &change.new_email]).await?;
            if !is_free(&change.new_email, &user).await? {
                return Ok(false);
            }

            let old_email = user.email.clone();
            let undo_token = tokens::new();
            let now = laravel::now().timestamp();
            update!(user {
                email: &change.new_email
            })
            .await?;
            update!(change {
                old_email: &old_email,
                confirmed_at: now,
                undo_token_hash: tokens::hash(&undo_token),
                undo_until: now + TIME_TO_UNDO
            })
            .await?;
            sign_in::close(&old_email).await?;

            let url = format!("{}?token={undo_token}", UNDO_EMAIL.url(language));
            mail::to((old_email, user.name))
                .locale(language.code())
                .queue(EmailAddressChanged::new(&user.email, url))
                .await?;

            Ok(true)
        })
        .await
}

/// Give the old address back, with every later change undone too, and sign out everywhere. Return the account.
pub async fn undo(token: &str) -> laravel::Result<Option<User>> {
    let Some(change) = to_undo(token).await? else {
        return Ok(None);
    };

    db::connection("postgres")?
        .transaction(async |_| {
            let mut user = locked(change.user_id).await?;
            let Some(change) = to_undo(token).await? else {
                return Ok(None);
            };
            lock_addresses([&user.email, &change.old_email]).await?;

            let undone = EmailChange::query()
                .filter(EmailChange::user_id.eq(user.id) & EmailChange::closed_at.is_null())
                .filter(EmailChange::confirmed_at.is_null() | EmailChange::confirmed_at.ge(change.confirmed_at));
            for replaced in undone.pluck(EmailChange::new_email).await? {
                sign_in::close(&replaced).await?;
            }
            undone.update().closed_at(laravel::now()).await?;

            update!(user {
                email: &change.old_email
            })
            .await?;
            sessions::end_all(user.id).await?;

            Ok(Some(user))
        })
        .await
}

/// The account, which nobody else can change until the end of the transaction.
async fn locked(user_id: u64) -> laravel::Result<User> {
    User::query().lock_for_update().find_or_fail(user_id).await
}

/// Always in the same order, so that two people who exchange their addresses don't wait for each other forever.
async fn lock_addresses(mut emails: [&str; 2]) -> laravel::Result<()> {
    emails.sort_unstable();
    for email in emails {
        User::lock_address(email).await?;
    }

    Ok(())
}

/// Whether this account may take the address.
async fn is_free(email: &str, user: &User) -> laravel::Result<bool> {
    Ok(User::find_by_email(email).await?.is_none() && !EmailChange::reserves(email, Some(user.id)).await?)
}

async fn close_pending(user_id: u64) -> laravel::Result<()> {
    EmailChange::query()
        .filter(EmailChange::user_id.eq(user_id))
        .filter(EmailChange::closed_at.is_null() & EmailChange::confirmed_at.is_null())
        .update()
        .closed_at(laravel::now())
        .await
        .map(drop)
}

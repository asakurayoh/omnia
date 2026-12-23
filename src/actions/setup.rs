//! The first run: a token, shown in the console, unlocks the page that creates the first administrator.

use std::net::IpAddr;

use laravel::db;
use laravel::model::{create, update};
use laravel::rate_limit::{self, Limit};
use spatie_activitylog::without_logging;
use spatie_permission::HasRoles;

use crate::models::{Locale, Setting, Unreadable, User, permissions};
use crate::support::network::network;

/// Wrong tokens allowed per minute and address, so the token can't be guessed.
const TOKEN_ATTEMPTS: Limit = Limit::per_minute(5);

/// Why setup didn't go ahead.
#[derive(Debug, PartialEq, Eq)]
pub enum Rejected {
    /// The first administrator already exists.
    AlreadyComplete,
    /// Too many tokens from this address: it must wait a minute.
    TooManyAttempts,
    /// Not the setup token.
    WrongToken,
}

/// The first administrator, as the setup page sends it.
pub struct Administrator<'a> {
    pub name: &'a str,
    pub email: &'a str,
    pub locale: Locale,
}

/// Whether the first administrator exists. Until then, every page leads to setup.
pub async fn completed() -> laravel::Result<bool> {
    User::query().exists().await
}

/// The setup token, generated the first time it's asked for. Unreadable once no key decrypts it: [`new_token`]
/// replaces it.
pub async fn token() -> laravel::Result<Result<String, Unreadable>> {
    match Setting::saved().await?.setup_token()? {
        Some(token) => Ok(token),
        None => new_token().await.map(Ok),
    }
}

/// A new setup token, replacing the one before, for instance if it leaked or no key decrypts it.
pub async fn new_token() -> laravel::Result<String> {
    Setting::regenerate_setup_token().await
}

/// Check `token` without completing setup, so the page catches a wrong one before the administrator step. Counts as
/// an attempt from `ip`, like [`complete`].
pub async fn check_token(ip: IpAddr, token: &str) -> laravel::Result<Result<(), Rejected>> {
    if completed().await? {
        return Ok(Err(Rejected::AlreadyComplete));
    }

    if !attempt(ip).await? {
        return Ok(Err(Rejected::TooManyAttempts));
    }

    if !Setting::current().await?.accepts_setup_token(token) {
        return Ok(Err(Rejected::WrongToken));
    }

    Ok(Ok(()))
}

/// Create the first administrator with `token`, and save the application's language. Locks the settings row, so two
/// concurrent submits can't both create one. The activity log starts after it: none of this is an entry.
pub async fn complete(
    ip: IpAddr,
    token: &str,
    administrator: Administrator<'_>,
) -> laravel::Result<Result<(), Rejected>> {
    if !attempt(ip).await? {
        return Ok(Err(Rejected::TooManyAttempts));
    }

    // Make sure the row exists before locking it...
    let settings = Setting::current().await?;

    let completing = db::transaction(async |_| {
        let mut settings = Setting::query()
            .filter(Setting::id.eq(settings.id))
            .lock_for_update()
            .first_or_fail()
            .await?;

        if completed().await? {
            return Ok(Err(Rejected::AlreadyComplete));
        }

        if !settings.accepts_setup_token(token) {
            return Ok(Err(Rejected::WrongToken));
        }

        let admin = create!(User {
            name: administrator.name,
            email: administrator.email,
            email_verified_at: laravel::now(),
        })
        .await?;
        admin.assign_role(permissions::ADMIN).await?;

        update!(settings {
            locale: administrator.locale,
            setup_token: None
        })
        .await?;

        Ok(Ok(()))
    });

    without_logging(completing).await
}

/// Count a token attempt from `ip`, and whether it's still allowed.
async fn attempt(ip: IpAddr) -> laravel::Result<bool> {
    Ok(rate_limit::attempt(&format!("setup:{}", network(ip)), TOKEN_ATTEMPTS)
        .await?
        .is_ok())
}

//! Sign in with Google, for users who already exist. The OAuth client comes from the settings, not `.env`.

use std::net::IpAddr;

use laravel::auth::social::{self, Provider};
use laravel::config::social::Credentials;
use laravel::db;
use laravel::model::update;
use laravel::prelude::*;

use crate::actions::activity_log;
use crate::actions::security_log::{self, Method, Reason};
use crate::models::{Setting, User};

/// Why a Google account didn't sign anyone in.
#[derive(Debug, PartialEq, Eq)]
pub enum Rejected {
    /// The user cancelled on Google's side.
    Denied,
    /// Not an account of the Workspace domain the settings require.
    WrongDomain,
    /// Linked to no user, and its verified email belongs to none that could be linked.
    UnknownAccount,
}

/// Google's account chooser, limited to the Workspace domain if the settings have one.
pub async fn redirect() -> laravel::Result<Redirect> {
    let (settings, credentials) = configured().await?;

    let mut parameters = vec![("prompt".to_owned(), "select_account".to_owned())];
    if let Some(domain) = settings.google_domain {
        parameters.push(("hd".to_owned(), domain));
    }

    social::provider(Provider::GOOGLE)
        .client(credentials)
        .with(parameters)
        .redirect()
}

/// The user that the account Google sent back to `ip` signs in as.
pub async fn user(ip: IpAddr) -> laravel::Result<Result<User, Rejected>> {
    let (settings, credentials) = configured().await?;

    let profile = match social::provider(Provider::GOOGLE).client(credentials).user().await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => return Ok(Err(Rejected::Denied)),
        Err(error) => return Err(error.into()),
    };

    let email = profile.email.as_ref().map(|email| email.address.as_str());

    // Google adds `hd` only to accounts that a Workspace domain manages...
    if let Some(domain) = &settings.google_domain
        && profile.raw["hd"].as_str() != Some(domain.as_str())
    {
        security_log::sign_in_refused(email, Method::Google, Reason::GoogleDomain, ip).await?;

        return Ok(Err(Rejected::WrongDomain));
    }

    let Some(user) = find_user(&profile).await? else {
        security_log::sign_in_refused(email, Method::Google, Reason::GoogleUnknown, ip).await?;

        return Ok(Err(Rejected::UnknownAccount));
    };
    security_log::signed_in(&user, Method::Google, ip).await?;

    Ok(Ok(user))
}

/// The settings and their Google OAuth client; a 404 while Google sign-in is off.
async fn configured() -> laravel::Result<(Setting, Credentials)> {
    let settings = Setting::current().await?;
    let Some(credentials) = settings.google_credentials() else {
        return Err(laravel::abort(404));
    };

    Ok((settings, credentials))
}

/// The user this Google account signs in as: the one it's linked to, or the one with its verified email, which
/// gets linked. Never a new user.
async fn find_user(profile: &social::User) -> laravel::Result<Option<User>> {
    let linked = User::first_where(User::provider.eq(&profile.provider) & User::provider_id.eq(&profile.id)).await?;

    if linked.is_some() {
        return Ok(linked);
    }

    let Some(email) = profile.verified_email().map(str::to_lowercase) else {
        return Ok(None);
    };

    // Under the lock that an email change also takes: a user whose address just changed isn't found anymore...
    db::transaction(async |_| {
        let Some(mut user) = User::query()
            .filter(User::email.eq(&email))
            .lock_for_update()
            .first()
            .await?
        else {
            return Ok(None);
        };

        // Already linked: by the same sign-in sent twice, or to another Google account, someone else's even with the
        // same address...
        if user.provider_id.is_some() {
            let is_same = user.provider.as_ref() == Some(&profile.provider)
                && user.provider_id.as_deref() == Some(profile.id.as_str());

            return Ok(is_same.then_some(user));
        }

        // Nobody is signed in yet: the link is the user's own doing. A copy names them, since the update borrows the
        // user...
        activity_log::as_user(&user.clone(), async {
            update!(user {
                provider: &profile.provider,
                provider_id: &profile.id
            })
            .await
        })
        .await?;

        Ok(Some(user))
    })
    .await
}

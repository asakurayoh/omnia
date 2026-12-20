//! Sign in with Google, for users who already exist. The OAuth client comes from the settings, not `.env`.

use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::model::update;
use laravel::prelude::*;

use crate::http::handlers::collection;
use crate::models::{Setting, User};

/// Send the user to Google's account chooser.
pub async fn create() -> laravel::Result<Redirect> {
    let settings = Setting::current().await?;
    let Some(credentials) = settings.google_credentials() else {
        return Err(laravel::abort(404));
    };

    let mut parameters = vec![("prompt".to_owned(), "select_account".to_owned())];
    if let Some(domain) = &settings.google_domain {
        parameters.push(("hd".to_owned(), domain.clone()));
    }

    social::provider(Provider::GOOGLE)
        .client(credentials)
        .with(parameters)
        .redirect()
}

/// Google sends the user back here once they picked an account.
pub async fn store(auth: Auth<User>) -> laravel::Result<Redirect> {
    let settings = Setting::current().await?;
    let Some(credentials) = settings.google_credentials() else {
        return Err(laravel::abort(404));
    };

    let profile = match social::provider(Provider::GOOGLE).client(credentials).user().await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => return Ok(Redirect::to("/login")),
        Err(error) => return Err(error.into()),
    };

    // Google adds `hd` only to accounts that a Workspace domain manages...
    if let Some(domain) = &settings.google_domain
        && profile.raw["hd"].as_str() != Some(domain.as_str())
    {
        return Ok(refused("errors.google_domain"));
    }

    let Some(user) = find_user(&profile).await? else {
        return Ok(refused("errors.google_unknown"));
    };

    auth.login(&user).remember(true).await?;

    Ok(Redirect::intended(collection::show, ()))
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

    let Some(mut user) = User::first_where(User::email.eq(&email)).await? else {
        return Ok(None);
    };

    // Already linked to another Google account: someone else's, even with the same address...
    if user.provider_id.is_some() {
        return Ok(None);
    }

    update!(user {
        provider: &profile.provider,
        provider_id: &profile.id
    })
    .await?;

    Ok(Some(user))
}

fn refused(reason: &str) -> Redirect {
    Redirect::to("/login").with("status", reason)
}

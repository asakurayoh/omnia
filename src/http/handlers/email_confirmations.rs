//! The link emailed to a new address. Opening it only shows a button, so that mail scanners that open links don't
//! change the email; the button does. Both work signed in or not, on any device.

use laravel::auth::Auth;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::str::Ulid;

use crate::actions::email_changes::{self, Rejected};
use crate::http::handlers::sessions;
use crate::models::User;

pub async fn create(Params((user, token)): Params<(Ulid, String)>, request: Request) -> laravel::Result<Page> {
    let checked = if request.has_valid_signature() {
        email_changes::check(&user, &token).await?
    } else {
        Err(Rejected::Invalid)
    };

    let (account, email, problem) = match checked {
        Ok((user, email)) => (Some(user.name), Some(email), None),
        Err(Rejected::Invalid) => (None, None, Some("invalid")),
        Err(Rejected::Taken) => (None, None, Some("taken")),
    };

    Ok(inertia::render(
        "Auth/ConfirmEmail",
        props! { account, email, problem, action => request.full_url() },
    ))
}

/// Change the email, sign the user out (the action ends their other sessions) and offer to sign in again.
pub async fn store(
    auth: Auth<User>,
    inertia: Inertia,
    Params((user, token)): Params<(Ulid, String)>,
    request: Request,
) -> laravel::Result<Redirect> {
    // Back to the link, which then says why it didn't work...
    if !request.has_valid_signature() {
        return Ok(Redirect::to(request.full_url()));
    }

    let user = match email_changes::confirm(&user, &token).await? {
        Ok(user) => user,
        Err(_) => return Ok(Redirect::to(request.full_url())),
    };

    // Another user signed in on this browser stays signed in...
    if auth.id().await? == Some(user.id) {
        auth.logout_current_device().await?;
        inertia.clear_history();
    }

    Ok(Redirect::to(route!(sessions::create, email = &user.email)?).with("status", "profile.email_changed"))
}

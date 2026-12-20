//! The "It wasn't me" link emailed to the old address, which puts it back. Like the confirmation link, opening it
//! only shows a button.

use laravel::auth::Auth;
use laravel::inertia::{Inertia, Page};
use laravel::prelude::*;
use laravel::str::Ulid;

use crate::actions::email_changes::{self, Rejected};
use crate::http::handlers::email_confirmations::{back_to_link, page, sign_in_again};
use crate::models::User;

pub async fn create(
    Params((user, reversion, token)): Params<(Ulid, String, String)>,
    request: Request,
) -> laravel::Result<Page> {
    let checked = if request.has_valid_signature() {
        email_changes::check_reversion(&user, &reversion, &token).await?
    } else {
        Err(Rejected::Invalid)
    };

    Ok(page("revert", checked, &request))
}

pub async fn store(
    auth: Auth<User>,
    inertia: Inertia,
    Params((user, reversion, token)): Params<(Ulid, String, String)>,
    request: Request,
) -> laravel::Result<Redirect> {
    if !request.has_valid_signature() {
        return Ok(back_to_link(&request));
    }

    match email_changes::revert(&user, &reversion, &token).await? {
        Ok(user) => sign_in_again(&auth, &inertia, &user, "profile.email_reverted").await,
        Err(_) => Ok(back_to_link(&request)),
    }
}

//! The link emailed to a new address. Opening it only shows a button, so that mail scanners that open links don't
//! change the email; the button does. Both work signed in or not, on any device. Reversion links work the same way.

use laravel::auth::Auth;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::str::Ulid;

use crate::actions::email_changes::{self, Rejected};
use crate::http::handlers::sessions;
use crate::models::User;

pub async fn create(Params((change, token)): Params<(Ulid, String)>, request: Request) -> laravel::Result<Page> {
    let checked = if request.has_valid_signature() {
        email_changes::check(&change, &token).await?
    } else {
        Err(Rejected::Invalid)
    };

    Ok(page("confirm", checked, &request))
}

pub async fn store(
    auth: Auth<User>,
    inertia: Inertia,
    Params((change, token)): Params<(Ulid, String)>,
    request: Request,
) -> laravel::Result<Redirect> {
    if !request.has_valid_signature() {
        return Ok(back_to_link(&request));
    }

    // Before the change, which ends this browser's session too...
    let signed_in = auth.id().await?;

    match email_changes::confirm(&change, &token).await? {
        Ok(user) => sign_in_again(&auth, &inertia, signed_in, &user, "profile.email_changed").await,
        Err(_) => Ok(back_to_link(&request)),
    }
}

/// The page of a link that changes the email (`confirm` or `revert`): what it would do, or why it can't.
pub(super) fn page(purpose: &str, checked: Result<(User, String), Rejected>, request: &Request) -> Page {
    let (account, email, problem) = match checked {
        Ok((user, email)) => (Some(user.name), Some(email), None),
        Err(rejected) => (None, None, Some(rejected)),
    };

    inertia::render(
        "Auth/EmailLink",
        props! { purpose, account, email, problem, action => request.full_url() },
    )
}

/// Back to the link, which then says why it didn't work.
pub(super) fn back_to_link(request: &Request) -> Redirect {
    Redirect::to(request.full_url())
}

/// Once a link changed the email of `user`: sign this browser out if it was theirs (the action ended all their
/// sessions), and offer to sign in with the address the link set. `signed_in` is the ID of who was signed in on it, read
/// before the change.
pub(super) async fn sign_in_again(
    auth: &Auth<User>,
    inertia: &Inertia,
    signed_in: Option<u64>,
    user: &User,
    status: &str,
) -> laravel::Result<Redirect> {
    // Another user signed in on this browser stays signed in...
    if signed_in == Some(user.id) {
        auth.logout_current_device().await?;
        inertia.clear_history();
    }

    Ok(Redirect::to(route!(sessions::create, email = &user.email)?).with("status", status))
}

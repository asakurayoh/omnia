use laravel::auth::Auth;
use laravel::head::{self, Head};
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel::{inertia, lang};
use tenancy::http::TenantNotFound;
use tenancy::prelude::*;

use crate::actions::memberships;
use crate::models::{Space, SpaceState, User};

/// Let only the members of the space in, and speak its language. Anyone else gets the answer of an unknown address.
#[middleware]
pub async fn enter_space(
    auth: Auth<User>,
    space: Current<Space>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let role = match auth.user().await? {
        Some(user) => memberships::role(&user, &space).await?,
        None => None,
    };
    if role.is_none() {
        return Err(TenantNotFound.into());
    }

    lang::set_locale(space.language.code());
    if space.state == SpaceState::Closed {
        head::merge(Head::new().title(lang::get!("This space is closed.")));
        return Ok(inertia::render("Spaces/Closed", ()).into_response());
    }

    Ok(next.run(request).await)
}

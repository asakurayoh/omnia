use laravel::auth::Auth;
use laravel::head::{self, Head};
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel::{inertia, lang};
use serde_json::json;
use tenancy::http::TenantNotFound;
use tenancy::prelude::*;

use crate::actions::memberships;
use crate::models::{Role, Space, SpaceState, User};
use crate::support::addresses::{LEAVE_SPACE, MEMBERS, SPACE_JOURNAL, SPACE_SETTINGS};

/// Let only the members of the space in, and speak its language. Anyone else gets the answer of an unknown address.
#[middleware]
pub async fn enter_space(
    auth: Auth<User>,
    space: Current<Space>,
    mut request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let role = match auth.user().await? {
        Some(user) => memberships::role(&user, &space).await?,
        None => None,
    };
    let Some(role) = role else {
        return Err(TenantNotFound.into());
    };

    lang::set_locale(space.language.code());
    if space.state == SpaceState::Closed {
        head::merge(Head::new().title(lang::get!("This space is closed.")));
        return Ok(inertia::render("Spaces/Closed", ()).into_response());
    }

    let for_managers = |link: String| (role == Role::Manager).then_some(link);
    inertia::share(
        "currentSpace",
        json!({
            "role": role,
            "links": {
                "home": space.path(),
                "members": for_managers(MEMBERS.in_space(&space)),
                "settings": for_managers(SPACE_SETTINGS.in_space(&space)),
                "journal": for_managers(SPACE_JOURNAL.in_space(&space)),
                "leave": LEAVE_SPACE.in_space(&space),
            },
        }),
    )?;
    request.extensions_mut().insert(role);

    Ok(next.run(request).await)
}

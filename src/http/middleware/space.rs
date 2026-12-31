use laravel::auth::Auth;
use laravel::head::{self, Head};
use laravel::http::{Next, middleware};
use laravel::inertia::{self, props};
use laravel::lang;
use laravel::prelude::*;
use serde_json::json;
use tenancy::http::TenantNotFound;
use tenancy::prelude::*;

use crate::actions::memberships;
use crate::actions::visits::{self, State};
use crate::models::{Role, Space, SpaceState, User};
use crate::support::addresses::{
    ADMIN_SPACE_VISIT, ITEM_TYPES, LEAVE_SPACE, MEMBERS, SHARED_FIELDS, SPACE_JOURNAL, SPACE_SETTINGS,
};

/// Let only the members of the space in, or a superadmin who visits it, and speak its language. Anyone else gets the
/// answer of an unknown address.
#[middleware]
pub async fn enter_space(
    auth: Auth<User>,
    space: Current<Space>,
    mut request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        return Err(TenantNotFound.into());
    };
    let membership = memberships::role(&user, &space).await?;
    let visit = visits::check(&user, &space, membership.is_some()).await?;
    if visit == Some(State::Over) {
        // In the language of the main site, like the administration that they came from...
        head::merge(Head::new().title(lang::get!("Your visit is over")));
        let page = inertia::render("Spaces/VisitOver", props! { space => &space.name });
        return Ok(page.with_status(StatusCode::FORBIDDEN).into_response());
    }
    let is_visiting = visit.is_some();
    let role = if is_visiting {
        visits::mark_request();
        Some(Role::Manager)
    } else {
        membership
    };
    let Some(role) = role else {
        return Err(TenantNotFound.into());
    };

    lang::set_locale(space.language.code());
    if space.state == SpaceState::Closed && !is_visiting {
        head::merge(Head::new().title(lang::get!("This space is closed.")));
        return Ok(inertia::render("Spaces/Closed", ()).into_response());
    }

    let for_managers = |link: String| (role == Role::Manager).then_some(link);
    let id = space.id.to_string();
    inertia::share(
        "currentSpace",
        json!({
            "role": role,
            "links": {
                "home": space.path(),
                "itemTypes": for_managers(ITEM_TYPES.in_space(&space)),
                "sharedFields": for_managers(SHARED_FIELDS.in_space(&space)),
                "members": for_managers(MEMBERS.in_space(&space)),
                "settings": for_managers(SPACE_SETTINGS.in_space(&space)),
                "journal": for_managers(SPACE_JOURNAL.in_space(&space)),
                "leave": (!is_visiting).then(|| LEAVE_SPACE.in_space(&space)),
            },
            "leaveVisit": is_visiting.then(|| ADMIN_SPACE_VISIT.with(|_| Some(&id))),
        }),
    )?;
    request.extensions_mut().insert(role);

    Ok(next.run(request).await)
}

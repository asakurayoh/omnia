use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::prelude::*;
use tenancy::prelude::*;

use crate::actions::memberships;
use crate::models::{Installation, Space, User};
use crate::support::addresses::LEAVE_SPACE;

/// Ask to confirm, or explain why the last manager must stay.
pub async fn create(Authenticated(user): Authenticated<User>, space: Current<Space>) -> laravel::Result<Page> {
    let can_leave = memberships::can_leave(&user, &space).await?;
    head::merge(Head::new().title(lang::get!("Leave the space")));

    Ok(inertia::render(
        "Spaces/Leave",
        props! { name => &space.name, canLeave => can_leave, action => LEAVE_SPACE.in_space(&space) },
    ))
}

pub async fn store(Authenticated(user): Authenticated<User>, space: Current<Space>) -> laravel::Result<Redirect> {
    if memberships::leave(&user, &space).await?.is_err() {
        return Ok(Redirect::to(LEAVE_SPACE.in_space(&space)));
    }

    left(&space).await
}

/// Lead someone who no longer belongs to the space out of it.
pub async fn left(space: &Space) -> laravel::Result<Redirect> {
    // The next page is in the language of the main site...
    lang::set_locale(Installation::current().await?.main_language().code());
    inertia::flash("toast", lang::get!("You left “:space”.", space = space.name))?;

    Ok(Redirect::to("/"))
}

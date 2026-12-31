//! The visit of a superadmin in a space.

use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::{inertia, lang};

use crate::actions::visits;
use crate::models::{Space, User};
use crate::support::addresses::ADMIN_SPACES;

pub async fn store(user: Authenticated<User>, space: Space) -> laravel::Result<Redirect> {
    visits::enter(&user, &space).await?;

    Ok(Redirect::to(space.path()))
}

pub async fn destroy(user: Authenticated<User>, space: Space) -> laravel::Result<Redirect> {
    visits::leave(&user, &space).await?;
    inertia::flash("toast", lang::get!("You left “:space”.", space = space.name))?;

    Ok(Redirect::to(ADMIN_SPACES.path()))
}

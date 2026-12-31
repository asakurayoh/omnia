use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::{inertia, lang};

use crate::actions::spaces;
use crate::models::{Space, User};
use crate::support::addresses::ADMIN_SPACES;

pub async fn store(user: Authenticated<User>, space: Space) -> laravel::Result<Redirect> {
    spaces::close(&user, &space).await?;

    inertia::flash("toast", lang::get!("The space is closed."))?;

    Ok(Redirect::to(ADMIN_SPACES.path()))
}

pub async fn destroy(user: Authenticated<User>, space: Space) -> laravel::Result<Redirect> {
    spaces::reopen(&user, &space).await?;

    inertia::flash("toast", lang::get!("The space is open again."))?;

    Ok(Redirect::to(ADMIN_SPACES.path()))
}

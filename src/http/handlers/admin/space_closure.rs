use laravel::auth::Authenticated;
use laravel::lang;
use laravel::prelude::*;

use crate::actions::spaces;
use crate::models::{Space, User};
use crate::support::addresses::ADMIN_SPACES;

pub async fn store(user: Authenticated<User>, space: Space) -> laravel::Result<Redirect> {
    spaces::close(&user, &space).await?;

    Ok(Redirect::to(ADMIN_SPACES.path()).with("status", lang::get!("The space is closed.")))
}

pub async fn destroy(user: Authenticated<User>, space: Space) -> laravel::Result<Redirect> {
    spaces::reopen(&user, &space).await?;

    Ok(Redirect::to(ADMIN_SPACES.path()).with("status", lang::get!("The space is open again.")))
}

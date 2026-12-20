use laravel::prelude::*;

use crate::http::handlers::dev::reveal;
use crate::models::{Setting, User};
use crate::support::codes;

pub async fn store() -> laravel::Result<Redirect> {
    if User::query().exists().await? {
        return Ok(Redirect::to("/login"));
    }

    let token = Setting::current().await?.regenerate_setup_token().await?;
    reveal("setup.token", &codes::grouped(&token))?;

    Ok(Redirect::to("/setup"))
}

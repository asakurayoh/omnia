use laravel::http::{Next, middleware};
use laravel::lang;
use laravel::prelude::*;

use crate::http::handlers::setup;
use crate::models::Installation;

/// Set the language of the main site, or lead to the setup until it is done. The development tools work without it.
#[middleware]
pub async fn open_main_site(request: Request, next: Next) -> laravel::Result<Response> {
    if request.path().starts_with("/_dev/") {
        return Ok(next.run(request).await);
    }

    let installation = Installation::current().await?;
    match installation.language {
        Some(language) if installation.is_installed() => lang::set_locale(language.code()),
        _ if request.path() == "/setup" => lang::set_locale(request.preferred_locale()),
        _ => return Ok(redirect!(setup::create).into_response()),
    }

    Ok(next.run(request).await)
}

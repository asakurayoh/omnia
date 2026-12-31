use laravel::head::{self, Head};
use laravel::http::{Next, middleware};
use laravel::lang;
use laravel::prelude::*;

use crate::http::handlers::setup;
use crate::models::Installation;

/// Set the language and the name of the main site, or lead to the setup until it is done. The development tools work
/// without it.
#[middleware]
pub async fn open_main_site(mut request: Request, next: Next) -> laravel::Result<Response> {
    if request.path().starts_with("/_dev/") {
        return Ok(next.run(request).await);
    }

    let installation = Installation::current().await?;
    match installation.language {
        Some(language) if installation.is_installed() => lang::set_locale(language.code()),
        _ if request.path() == "/setup" => lang::set_locale(request.preferred_locale()),
        _ => return Ok(redirect!(setup::create).into_response()),
    }

    // A template panics with a second `%s`: an invisible character splits the one of the name...
    let name = installation.name.replace("%s", "%\u{200B}s");
    head::merge(Head::new().title_template(format!("%s · {name}")));
    request.extensions_mut().insert(installation);

    Ok(next.run(request).await)
}

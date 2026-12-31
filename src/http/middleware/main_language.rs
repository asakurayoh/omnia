use laravel::http::{Method, Next, middleware};
use laravel::prelude::*;

use crate::support::addresses;

/// Redirect a page of the main site to its address in the language of the site.
#[middleware]
pub async fn in_main_language(request: Request, next: Next) -> Response {
    let translated = addresses::translated(request.path()).filter(|path| *path != request.path());

    match translated {
        Some(path) if *request.method() == Method::GET => {
            let query = request
                .uri()
                .query()
                .map(|query| format!("?{query}"))
                .unwrap_or_default();
            Redirect::to(format!("{path}{query}")).into_response()
        }
        _ => next.run(request).await,
    }
}

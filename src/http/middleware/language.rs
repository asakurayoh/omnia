use laravel::http::{Method, Next, middleware};
use laravel::prelude::*;

use crate::support::addresses::Address;

/// Redirect a page to its address in the language of the main site, or of the space.
#[middleware]
pub async fn in_current_language(request: Request, next: Next, pages: &'static [&'static Address]) -> Response {
    match translated(&request, pages) {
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

/// The path of the same page in the current language, unless the request already has it.
fn translated(request: &Request, pages: &[&Address]) -> Option<String> {
    let route = request.current_route()?.uri();
    let page = pages.iter().find(|page| [page.en, page.fr].contains(&route))?;

    // The parameters are at the same place in both languages, and stay encoded as they came...
    (page.path() != route).then(|| {
        page.path()
            .split('/')
            .zip(request.path().split('/'))
            .map(|(word, given)| if word.starts_with('{') { given } else { word })
            .collect::<Vec<_>>()
            .join("/")
    })
}

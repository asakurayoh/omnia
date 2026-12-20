use laravel::auth::Authenticate;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::help::{self, Reader};

/// A visitor who opens a help page that isn't public signs in first, then lands back on it, as `Authenticate` does for
/// any other page. Signed in, the handler decides: a page the user may not read is a 404.
#[middleware]
pub async fn sign_in_for_restricted_help(
    Params(slug): Params<String>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    match help::Page::find(&slug) {
        Some(page) if !page.readable_by(&Reader::Visitor) => Authenticate.handle(request, next).await,
        _ => Ok(next.run(request).await),
    }
}

use laravel::prelude::*;

use crate::http::handlers::robots;

/// Files at the root of `public/`, which the `/{tenant}` route would hide. They need no session.
pub fn routes(route: &mut Router) {
    route.get("/robots.txt", robots::show);
}

use laravel::prelude::*;
use tenancy::http::IdentifyTenantByPath;

use crate::http::handlers::{spaces, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    // `{tenant}` is the address of a space. Every page of a space goes in this group, which opens it...
    route
        .prefix("/{tenant}")
        .middleware(IdentifyTenantByPath)
        .group(|route| {
            route.get("/", spaces::show);
        });

    route.fallback(async || laravel::abort(404));
}

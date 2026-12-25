use laravel::http::middleware::CacheHeaders;
use laravel::prelude::*;

use crate::http::handlers::{manifests, offline_pages, service_workers};
use crate::offline;

/// What lets a browser install Omnia and say when there is no connection (see `docs/deployment.md#installing-omnia`).
/// These routes run outside the `web` group: a browser asks for them on its own, and must not start a session.
pub fn routes(route: &mut Router) {
    route.middleware(CacheHeaders::new().no_cache()).group(|route| {
        route.get("/manifest.webmanifest", manifests::show);
        route.get("/sw.js", service_workers::show);
        route.get(offline::PATH, offline_pages::show);
    });
}

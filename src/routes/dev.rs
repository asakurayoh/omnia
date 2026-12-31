use laravel::prelude::*;

use crate::http::handlers::dev;

/// Development tools, registered in the `local` environment only.
pub fn routes(route: &mut Router) {
    route.get("/_dev/interface/{page?}", dev::interface::show);
    route.get("/_dev/mail", dev::mail::show);
}

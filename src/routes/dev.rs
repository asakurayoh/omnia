use laravel::prelude::*;

use crate::http::handlers::dev;

/// Development tools, registered in the `local` environment only.
pub fn routes(route: &mut Router) {
    route.get("/_dev/interface/{page?}", dev::interface::show);
    route.get("/_dev/mail", dev::mail::show);

    // The developer toolbar...
    route.get("/_dev/toolbar", dev::toolbar::show);
    route.post("/_dev/setup-token", dev::setup_token::store);
    route.put("/_dev/setup-token", dev::setup_token::update);
    route.post("/_dev/session", dev::session::store);
    route.put("/_dev/role", dev::role::update);
    route.post("/_dev/sign-in-code", dev::sign_in_code::store);
    route.get("/_dev/email-link", dev::email_link::show);
    route.delete("/_dev/invitation", dev::invitation::destroy);
    route.delete("/_dev/manager-request", dev::manager_request::destroy);
    route.delete("/_dev/visit", dev::visit::destroy);
    route.get("/_dev/logs", dev::logs::index);
    route.post("/_dev/space-erasure", dev::space_erasure::store);
    route.post("/_dev/demo-data", dev::demo_data::store);
    route.delete("/_dev/database", dev::database::destroy);
}

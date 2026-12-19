use laravel::prelude::*;

use crate::http::handlers::mockups;

pub fn routes(route: &mut Router) {
    route.get("/setup", mockups::setup);
    route.post("/setup", mockups::store_setup);
    route.get("/login", mockups::login);
    route.get("/login/code", mockups::verify_code);
    route.post("/login/code", mockups::send_code);
    route.get("/", mockups::dashboard);
    route.get("/settings", mockups::settings);
    route.get("/mockups/mail/login-code", mockups::login_code_mail);

    route.fallback(async || laravel::abort(404));
}

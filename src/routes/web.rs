use laravel::prelude::*;

use crate::http::handlers::{mockups, setup};
use crate::http::middleware::redirect_to_setup;

pub fn routes(route: &mut Router) {
    route.get("/setup", setup::create);
    route.post("/setup", setup::store);

    route.middleware(redirect_to_setup).group(|route| {
        route.get("/login", mockups::login);
        route.get("/login/code", mockups::verify_code);
        route.post("/login/code", mockups::send_code);
        route.get("/", mockups::dashboard);
        route.get("/settings", mockups::settings);
        route.get("/mockups/mail/login-code", mockups::login_code_mail);
    });

    route.fallback(async || laravel::abort(404));
}

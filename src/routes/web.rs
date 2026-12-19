use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{dashboard, mockups, sessions, setup};
use crate::http::middleware::redirect_to_setup;

pub fn routes(route: &mut Router) {
    route.get("/setup", setup::create);
    route.post("/setup", setup::store);

    route.middleware(redirect_to_setup).group(|route| {
        route.middleware(RedirectIfAuthenticated).group(|route| {
            route.get("/login", sessions::create);
            route.get("/login/code", mockups::verify_code);
            route.post("/login/code", mockups::send_code);
        });

        route.middleware(Authenticate).group(|route| {
            route.get("/", dashboard::show);
            route.post("/logout", sessions::destroy);
            route.get("/settings", mockups::settings);
            route.get("/mockups/mail/login-code", mockups::login_code_mail);
        });
    });

    route.fallback(async || laravel::abort(404));
}

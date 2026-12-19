use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{
    dashboard, general_settings, google_sessions, google_settings, login_codes, sessions, settings, setup, setup_tokens,
};
use crate::http::middleware::redirect_to_setup;

pub fn routes(route: &mut Router) {
    route.get("/setup", setup::create);
    route.post("/setup", setup::store);
    route.post("/setup/token", setup_tokens::store);

    route.middleware(redirect_to_setup).group(|route| {
        route.middleware(RedirectIfAuthenticated).group(|route| {
            route.get("/login", sessions::create);
            route.post("/login", sessions::store);
            route.get("/login/code", login_codes::create);
            route.post("/login/code", login_codes::store);
            route.get("/auth/google/redirect", google_sessions::create);
            route.get("/auth/google/callback", google_sessions::store);
        });

        route.middleware(Authenticate).group(|route| {
            route.get("/", dashboard::show);
            route.post("/logout", sessions::destroy);
            route.get("/settings", settings::edit);
            route.put("/settings/general", general_settings::update);
            route.put("/settings/google", google_settings::update);
            route.delete("/settings/google", google_settings::destroy);
        });
    });

    route.fallback(async || laravel::abort(404));
}

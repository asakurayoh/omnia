use laravel::prelude::*;

use crate::http::handlers::dev::{google_settings, locale, login_codes, mail_previews, resets, sessions, setup_tokens};

/// The dev toolbar's shortcuts, registered only where `DevToolbar::enabled` (see `docs/dev-toolbar.md`).
pub fn routes(route: &mut Router) {
    route.prefix("/_dev").group(|route| {
        route.post("/reset", resets::store);
        route.post("/setup-token", setup_tokens::store);
        route.post("/login-code", login_codes::store);
        route.put("/google", google_settings::update);
        route.delete("/google", google_settings::destroy);
        route.put("/locale", locale::update);
        route.post("/sessions", sessions::store);
        route.get("/mail", mail_previews::index);
        route.get("/mail/{mail}", mail_previews::show);
    });
}

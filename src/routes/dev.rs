use laravel::prelude::*;

use crate::http::handlers::dev::{
    activity_logs, demo_data, google_settings, locale, login_codes, logs, mail_previews, resets, sessions, setup_tokens,
};
use crate::http::handlers::profile_themes;
use crate::http::middleware::skip_activity_log;

/// The dev toolbar's shortcuts, registered only where `DevToolbar::enabled` (see `docs/dev-toolbar.md`).
pub fn routes(route: &mut Router) {
    route.prefix("/_dev").middleware(skip_activity_log).group(|route| {
        route.post("/reset", resets::store);
        route.post("/demo-data", demo_data::store);
        route.delete("/activity-log", activity_logs::destroy);
        route.post("/setup-token", setup_tokens::store);
        route.post("/login-code", login_codes::store);
        route.put("/google", google_settings::update);
        route.delete("/google", google_settings::destroy);
        route.put("/locale", locale::update);
        route.put("/theme", profile_themes::update);
        route.post("/sessions", sessions::store);
        route.get("/logs", logs::index);
        route.get("/mail", mail_previews::index);
        route.get("/mail/{mail}", mail_previews::show);
    });
}

use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{
    collection, general_settings, google_sessions, google_settings, item_type_order, item_type_properties, item_types,
    login_codes, sessions, settings, setup, setup_tokens,
};
use crate::http::middleware::{redirect_to_setup, require_mail_delivery};

pub fn routes(route: &mut Router) {
    route.get("/setup", setup::create);
    route.post("/setup", setup::store);
    route.post("/setup/token", setup_tokens::store);

    route.middleware(redirect_to_setup).group(|route| {
        route.middleware(RedirectIfAuthenticated).group(|route| {
            route.get("/login", sessions::create);
            route.get("/auth/google/redirect", google_sessions::create);
            route.get("/auth/google/callback", google_sessions::store);

            route.middleware(require_mail_delivery).group(|route| {
                route.post("/login", sessions::store);
                route.get("/login/code", login_codes::create);
                route.post("/login/code", login_codes::store);
            });
        });

        route.middleware(Authenticate).group(|route| {
            route.get("/", collection::show);
            route.post("/logout", sessions::destroy);
            route.get("/settings", settings::edit);
            route.put("/settings/general", general_settings::update);
            route.put("/settings/google", google_settings::update);
            route.delete("/settings/google", google_settings::destroy);
            route.get("/item-types", item_types::index);
            route.post("/item-types", item_types::store).precognitive();
            route.put("/item-types/order", item_type_order::update);
            route.put("/item-types/{item_type}", item_types::update);
            route.delete("/item-types/{item_type}", item_types::destroy);
            route.put("/item-types/{item_type}/properties", item_type_properties::update);
        });
    });

    route.fallback(async || laravel::abort(404));
}

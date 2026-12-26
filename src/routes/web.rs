use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{
    activity_log, assistant_authorizations, assistant_settings, assistants, bulk_items, collection, collection_types,
    diagnostics, email_confirmations, email_reversions, entities, entity_histories, entity_images, entity_lists,
    entity_merges, entity_options, entity_type_headers, entity_type_layouts, entity_type_order, entity_type_properties,
    entity_type_sort_titles, entity_types, general_settings, google_sessions, google_settings, help_pages,
    item_histories, item_images, item_options, item_selections, item_type_headers, item_type_layouts, item_type_order,
    item_type_properties, item_type_sort_titles, item_types, items, list_displays, login_codes, pending_emails,
    profile, profile_gravatars, profile_images, profile_pictures, profile_themes, saved_views, sent_images, sessions,
    settings, setup, setup_tokens, shared_properties, shared_property_sharing, sort_orders, statistics,
    statistics_entities, statistics_types,
};
use crate::http::middleware::{
    attribute_activity, protect_against_spam, redirect_to_setup, require_assistants, require_mail_delivery,
    sign_in_for_restricted_help,
};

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
                route
                    .post("/login/code", login_codes::store)
                    .middleware(protect_against_spam);
            });
        });

        // The links emailed to the new and the old address work signed in or not, on any device...
        route.middleware(require_mail_delivery).group(|route| {
            route.get(
                "/email-confirmations/{email_change}/{token}",
                email_confirmations::create,
            );
            route.post(
                "/email-confirmations/{email_change}/{token}",
                email_confirmations::store,
            );
            route.get("/email-reversions/{email_change}/{token}", email_reversions::create);
            route.post("/email-reversions/{email_change}/{token}", email_reversions::store);
        });

        // Outside Authenticate: visitors read the public pages, and sign_in_for_restricted_help sends them to sign in
        // for the others.
        route.get("/help", help_pages::index);
        route
            .get("/help/{page}", help_pages::show)
            .middleware(sign_in_for_restricted_help);

        // Outside the group below: while assistants are off, these pages don't exist, even for a visitor.
        route
            .middleware((require_assistants, Authenticate, attribute_activity))
            .group(|route| {
                route.get("/assistants", assistants::index);
                route.delete("/assistants/{assistant}", assistants::destroy);
                route.get("/oauth/authorize", assistant_authorizations::create);
                route.post("/oauth/authorize", assistant_authorizations::store);
            });

        route.middleware((Authenticate, attribute_activity)).group(|route| {
            route.get("/", collection::show);
            route.get("/collection/{item_type:slug}", collection_types::show);
            route.get("/statistics", statistics::show);
            route.get("/statistics/{item_type:slug}", statistics_types::show);
            route
                .get(
                    "/statistics/{item_type:slug}/properties/{item_type_property}/entities",
                    statistics_entities::index,
                )
                .scope_bindings();
            route.post("/logout", sessions::destroy);
            route.get("/profile", profile::edit);
            route.put("/profile", profile::update);
            route.delete("/profile/pending-email", pending_emails::destroy);
            route.put("/profile/theme", profile_themes::update);
            route.put("/profile/picture", profile_pictures::update);
            route.get("/profile/images/{image}/{width}", profile_images::show);
            route.get("/profile/gravatar", profile_gravatars::show);
            route.get(crate::diagnostics::PATH, diagnostics::show);
            route.get("/settings", settings::edit);
            route.put("/settings/general", general_settings::update);
            route.put("/settings/google", google_settings::update);
            route.delete("/settings/google", google_settings::destroy);
            route.put("/settings/assistants", assistant_settings::update);
            route.get("/item-types", item_types::index);
            route.post("/item-types", item_types::store).precognitive();
            route.put("/item-types/order", item_type_order::update);
            route.post("/item-types/shared-properties", shared_properties::store);
            route.put(
                "/item-types/shared-properties/{shared_property}",
                shared_properties::update,
            );
            route.delete(
                "/item-types/shared-properties/{shared_property}",
                shared_properties::destroy,
            );
            route.delete(
                "/item-types/shared-properties/{shared_property}/sharing",
                shared_property_sharing::destroy,
            );
            route.put("/item-types/{item_type}", item_types::update);
            route.delete("/item-types/{item_type}", item_types::destroy);
            route.put("/item-types/{item_type}/properties", item_type_properties::update);
            route.put("/item-types/{item_type}/header", item_type_headers::update);
            route.put("/item-types/{item_type}/sort-title", item_type_sort_titles::update);
            route.put("/item-types/{item_type}/layout", item_type_layouts::update);
            route.get("/entity-types", entity_types::index);
            route.post("/entity-types", entity_types::store).precognitive();
            route.put("/entity-types/order", entity_type_order::update);
            route.put("/entity-types/{entity_type}", entity_types::update);
            route.delete("/entity-types/{entity_type}", entity_types::destroy);
            route.put("/entity-types/{entity_type}/properties", entity_type_properties::update);
            route.put("/entity-types/{entity_type}/header", entity_type_headers::update);
            route.put(
                "/entity-types/{entity_type}/sort-title",
                entity_type_sort_titles::update,
            );
            route.put("/entity-types/{entity_type}/layout", entity_type_layouts::update);
            route.put("/sort-order", sort_orders::update);
            route.put("/list-display", list_displays::update);
            route.post("/saved-views", saved_views::store);
            route.put("/saved-views/{saved_view}", saved_views::update);
            route.delete("/saved-views/{saved_view}", saved_views::destroy);
            route.post("/sent-images", sent_images::store);
            route.post("/items", items::store);
            // Before `/items/{item}`, which would take them for an item.
            route.put("/items/bulk", bulk_items::update);
            route.delete("/items/bulk", bulk_items::destroy);
            route.get("/items/selection", item_selections::index);
            route.post("/items/selection", item_selections::show);
            route.get("/items/options", item_options::index);
            route.get("/items/{item}", items::show);
            route.put("/items/{item}", items::update);
            route.delete("/items/{item}", items::destroy);
            route.get("/items/{item}/history", item_histories::show);
            route.get("/items/{item}/images/{image}/{width}", item_images::show);
            route.get("/entities", entity_lists::index);
            route.get("/entities/{entity_type:slug}", entities::index);
            route.get("/entities/{entity_type:slug}/options", entity_options::index);
            route.get("/entities/{entity_type:slug}/{entity}", entities::show);
            route.get("/entities/{entity}/history", entity_histories::show);
            route.get("/entities/{entity}/images/{image}/{width}", entity_images::show);
            route.get("/entities/{entity}/merge", entity_merges::create);
            route.post("/entities/{entity}/merge", entity_merges::store);
            route.post("/entities", entities::store);
            route.put("/entities/{entity}", entities::update);
            route.delete("/entities/{entity}", entities::destroy);
            route.get("/activity-log", activity_log::index);
        });
    });

    route.fallback(async || laravel::abort(404));
}

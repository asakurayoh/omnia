use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use super::dev_toolbar::CHOICE;
use crate::actions::setup;
use crate::config::dev_toolbar::DevToolbar;
use crate::http::handlers::login_codes;
use crate::models::{EntityType, Setting, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let settings = Setting::current().await?;
        let user: Option<User> = request.user().await?;
        let dev_toolbar = dev_toolbar(request, &settings, user.is_some()).await?;
        let entity_menu = if user.is_some() {
            entity_menu().await?
        } else {
            Vec::new()
        };
        let user = match user {
            Some(user) => Some(user_props(user).await?),
            None => None,
        };

        Ok(props! {
            appName => laravel::config().app.name.clone(),
            locale => settings.locale,
            auth => json!({ "user": user }),
            entityMenu => entity_menu,
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            devToolbar => dev_toolbar,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

/// Only what pages need about the signed-in user, with the names of every permission their roles give them.
async fn user_props(user: User) -> laravel::Result<Value> {
    let permissions = user.permission_names().await?;

    Ok(json!({
        "id": user.id,
        "name": user.name,
        "email": user.email,
        "theme": user.theme,
        "permissions": permissions,
    }))
}

/// What the Entities menu lists: the entity types, in the administrators' order. It isn't named `entityTypes`, a prop of
/// some pages, which would replace it there.
async fn entity_menu() -> laravel::Result<Vec<Value>> {
    Ok(EntityType::in_order()
        .get()
        .await?
        .iter()
        .map(|entity_type| json!({ "plural": entity_type.plural, "slug": entity_type.slug }))
        .collect())
}

/// What the dev toolbar needs, only where it's enabled: elsewhere its routes don't exist, and it stays hidden.
async fn dev_toolbar(request: &Request, settings: &Setting, signed_in: bool) -> laravel::Result<Option<Value>> {
    if !DevToolbar::enabled(&laravel::config()) {
        return Ok(None);
    }

    let installed = setup::completed().await?;
    let users = if installed && !signed_in {
        User::by_name().await?
    } else {
        Vec::new()
    };

    let session = request.session().ok();

    Ok(Some(json!({
        "installed": installed,
        "google": settings.has_google(),
        "loginEmail": session.and_then(|session| session.get::<String>(login_codes::EMAIL)),
        "choice": session.and_then(|session| session.get::<String>(CHOICE)),
        "users": users
            .iter()
            .map(|user| json!({ "id": user.id, "name": user.name, "email": user.email }))
            .collect::<Vec<_>>(),
    })))
}

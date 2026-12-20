use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::{Value, json};
use spatie_permission::HasRoles;

use crate::actions::setup;
use crate::config::dev_toolbar::DevToolbar;
use crate::http::handlers::login_codes;
use crate::models::{Setting, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let settings = Setting::current().await?;
        let user: Option<User> = request.user().await?;
        let dev_toolbar = dev_toolbar(request, &settings, user.is_some()).await?;
        let user = match user {
            Some(user) => Some(user_props(user).await?),
            None => None,
        };

        Ok(props! {
            appName => laravel::config().app.name.clone(),
            locale => settings.locale,
            auth => json!({ "user": user }),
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
    let permissions: Vec<String> = user
        .get_all_permissions()
        .await?
        .into_iter()
        .map(|permission| permission.name)
        .collect();

    Ok(json!({
        "id": user.id,
        "name": user.name,
        "email": user.email,
        "permissions": permissions,
    }))
}

/// What the dev toolbar needs, only where it's enabled: elsewhere its routes don't exist, and it stays hidden.
async fn dev_toolbar(request: &Request, settings: &Setting, signed_in: bool) -> laravel::Result<Option<Value>> {
    if !DevToolbar::enabled(&laravel::config()) {
        return Ok(None);
    }

    let installed = setup::completed().await?;
    let users = if installed && !signed_in {
        User::query().order_by(User::name).get().await?
    } else {
        Vec::new()
    };

    Ok(Some(json!({
        "installed": installed,
        "google": settings.has_google(),
        "loginEmail": request.session().ok().and_then(|session| session.get::<String>(login_codes::EMAIL)),
        "users": users
            .iter()
            .map(|user| json!({ "id": user.id, "name": user.name, "email": user.email }))
            .collect::<Vec<_>>(),
    })))
}

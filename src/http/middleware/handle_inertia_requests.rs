use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::{Value, json};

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

        Ok(props! {
            name => laravel::config().app.name.clone(),
            locale => settings.locale,
            auth => json!({
                "user": user.map(|user| json!({
                    "id": user.id,
                    "name": user.name,
                    "email": user.email,
                    "is_admin": user.is_admin,
                })),
            }),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            devToolbar => dev_toolbar,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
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

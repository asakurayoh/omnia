use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Setting, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let settings = Setting::current().await?;
        let user: Option<User> = request.user().await?;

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
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;
use crate::support::addresses;
use crate::support::locale::Locale;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    fn configure(&self, config: inertia::Config) -> inertia::Config {
        // Signing out throws away the key, so that the browser's Back button shows nothing...
        config.encrypt_history(true)
    }

    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        Ok(props! {
            addresses => addresses::for_pages(),
            locale => Locale::current(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            user => user.map(|user| json!({ "name": user.name })),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

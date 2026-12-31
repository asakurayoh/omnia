use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::memberships;
use crate::models::{Installation, User};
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
            // Read once the page is ready, since a space has its own language...
            locale => inertia::lazy(async || Locale::current()),
            siteName => request.extension::<Installation>().map(|installation| installation.name.clone()),
            user => user.as_ref().map(|user| json!({ "name": user.name, "superadmin": user.superadmin })),
            // Only counted for a page, not before a redirect...
            hasSeveralSpaces => inertia::lazy(async move || match &user {
                Some(user) => memberships::has_several_spaces(user).await,
                None => Ok(false),
            }),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

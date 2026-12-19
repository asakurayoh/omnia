use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::http::handlers::mockups::Preview;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let preview = request.query::<Preview>().await?;

        Ok(props! {
            name => laravel::config().app.name.clone(),
            locale => preview.locale(request.session().ok()),
            auth => props! {
                user => props! { id => 1, name => "Ada Lovelace", email => "ada@example.com", is_admin => true },
            },
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

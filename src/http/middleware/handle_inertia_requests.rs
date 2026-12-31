use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::support::addresses;
use crate::support::locale::Locale;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        Ok(props! {
            addresses => addresses::for_pages(),
            locale => Locale::current(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

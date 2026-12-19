use laravel::auth::Auth;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;

use crate::models::{Setting, User};
use crate::support;

#[laravel::query]
pub struct LoginQuery {
    email: Option<String>,
}

#[laravel::auth::page(login)]
pub async fn create(Query(query): Query<LoginQuery>) -> laravel::Result<Page> {
    let settings = Setting::current().await?;

    Ok(inertia::render(
        "Auth/Login",
        props! {
            googleEnabled => settings.has_google(),
            codeEnabled => support::mail::delivers(),
            email => query.email,
        },
    ))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(Redirect::to("/login"))
}

use laravel::auth::Auth;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::actions::login_codes::{self, Rejected};
use crate::actions::security_log;
use crate::http::handlers::{collection, login_codes as login_code_pages};
use crate::models::{Setting, User};
use crate::support;

#[laravel::input]
#[validate(anyone)]
pub struct SignIn {
    #[validate(required.message("errors.required"), max_length(32).message("errors.code_invalid"))]
    code: String,
}

#[laravel::query]
pub struct LoginQuery {
    email: Option<String>,
}

#[laravel::auth::page(login)]
pub async fn create(Query(query): Query<LoginQuery>) -> laravel::Result<Page> {
    let settings = Setting::current().await?;
    let code_enabled = support::mail::delivers();
    let honeypot = if code_enabled {
        Some(support::honeypot::fields().await?)
    } else {
        None
    };

    Ok(inertia::render(
        "Auth/Login",
        props! {
            googleEnabled => settings.has_google(),
            codeEnabled => code_enabled,
            email => query.email,
            honeypot,
        },
    ))
}

/// Sign in with the code sent to the address kept in the session.
pub async fn store(auth: Auth<User>, form: ValidRequest<SignIn>) -> laravel::Result<Redirect> {
    let Some(email) = form.request().session()?.get::<String>(login_code_pages::EMAIL) else {
        return Ok(Redirect::to("/login"));
    };

    let user = match login_codes::redeem(form.request().ip(), &email, &form.code).await? {
        Ok(user) => user,
        Err(Rejected::Invalid) => invalid!(code => "errors.code_invalid"),
        Err(Rejected::TooManyAttempts) => invalid!(code => "errors.code_attempts"),
    };

    auth.login(&user).remember(true).await?;

    Ok(Redirect::intended(collection::show, ()))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    auth: Auth<User>,
    inertia: Inertia,
    request: Request,
) -> laravel::Result<Redirect> {
    security_log::signed_out(&user, request.ip()).await?;
    auth.logout().await?;

    inertia.clear_history();

    Ok(Redirect::to("/login"))
}

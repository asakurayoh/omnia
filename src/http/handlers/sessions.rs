use laravel::auth::Auth;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::actions::login_codes::{self, Rejected};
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

    Ok(inertia::render(
        "Auth/Login",
        props! {
            googleEnabled => settings.has_google(),
            codeEnabled => support::mail::delivers(),
            email => query.email,
        },
    ))
}

/// Sign in with the code sent to the address kept in the session.
pub async fn store(auth: Auth<User>, form: ValidRequest<SignIn>) -> laravel::Result<Redirect> {
    if !support::mail::delivers() {
        return Err(laravel::abort(404));
    }

    let Some(email) = form.request().session()?.get::<String>(login_code_pages::EMAIL) else {
        return Ok(Redirect::to("/login"));
    };

    let user = match login_codes::redeem(&email, &form.code).await? {
        Ok(user) => user,
        Err(Rejected::Invalid) => invalid!(code => "errors.code_invalid"),
        Err(Rejected::TooManyAttempts) => invalid!(code => "errors.code_attempts"),
    };

    auth.login(&user).remember(true).await?;

    Ok(Redirect::intended(collection::show, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(Redirect::to("/login"))
}

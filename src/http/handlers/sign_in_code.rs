use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::head::{self, Head};
use laravel::inertia::{self, props};
use laravel::lang;
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::validation::invalid;

use crate::actions;
use crate::http::handlers::home;
use crate::http::handlers::sign_in::REQUEST_KEY;
use crate::models::{SignInRequest, User};
use crate::support::addresses::SIGN_IN;

pub async fn create(session: Session) -> laravel::Result<Response> {
    let request = match session.get::<Ulid>(REQUEST_KEY) {
        Some(id) => SignInRequest::find(id).await?,
        None => None,
    };
    // An expired or used request keeps the page, which then says that the code doesn't work...
    let Some(request) = request else {
        return Ok(Redirect::to(SIGN_IN.path()).into_response());
    };
    head::merge(Head::new().title(lang::get!("Check your email")));

    let page = inertia::render(
        "SignIn/Code",
        props! { email => request.email, remember => request.remember },
    );
    Ok(page.into_response())
}

#[laravel::input]
#[validate(anyone)]
pub struct EnterCode {
    /// A `Password` stays out of the logs and of the old input.
    #[validate(required.message("Fill in this field."))]
    code: Password,
}

pub async fn store(auth: Auth<User>, request: Request) -> laravel::Result<Redirect> {
    let session = request.session()?;
    let Some(id) = session.get::<Ulid>(REQUEST_KEY) else {
        return Ok(Redirect::to(SIGN_IN.path()));
    };
    let form = request.validate::<EnterCode>().await?;
    let code: String = form.code.as_str().split_whitespace().collect();

    let Some((user, remember)) = actions::sign_in::verify(id, &code).await? else {
        invalid!(code => lang::get!("This code doesn't work. Check it, or ask for a new one."));
    };
    session.forget(REQUEST_KEY);
    auth.login(&user).remember(remember).await?;

    Ok(Redirect::intended(home::show, ()))
}

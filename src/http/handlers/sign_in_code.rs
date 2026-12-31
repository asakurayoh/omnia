use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::head::{self, Head};
use laravel::inertia::{self, props};
use laravel::lang;
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::validation::invalid;

use crate::actions;
use crate::http::handlers::{home, invitation};
use crate::models::{SignInRequest, User};
use crate::support::addresses::{INVITATION, SIGN_IN};

pub async fn create(session: Session) -> laravel::Result<Response> {
    // An expired or used request keeps the page, which then says that the code doesn't work...
    let Some(request) = SignInRequest::of(&session).await? else {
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
    let Some(id) = session.get::<Ulid>(SignInRequest::SESSION_KEY) else {
        return Ok(Redirect::to(SIGN_IN.path()));
    };
    let form = request.validate::<EnterCode>().await?;
    let code = form.code.as_str().split_whitespace().collect::<String>().to_uppercase();

    let Some((user, remember)) = actions::sign_in::verify(id, &code).await? else {
        invalid!(code => lang::get!("This code doesn't work. Check it, or ask for a new one."));
    };
    session.forget(SignInRequest::SESSION_KEY);
    auth.login(&user).remember(remember).await?;

    // Someone who had to sign in before accepting an invitation...
    let opened = invitation::opened(session).await?;
    if opened.is_some_and(|opened| opened.invitation.email == user.email) {
        return Ok(Redirect::to(INVITATION));
    }

    Ok(Redirect::intended(home::show, ()))
}

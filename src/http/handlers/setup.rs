use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::actions::setup::{self, Administrator, Rejected};
use crate::models::Locale;

const COMPLETED_EMAIL: &str = "setup.completed_email";

#[laravel::input]
#[validate(anyone)]
pub struct CompleteSetup {
    #[validate(invalid = "errors.invalid")]
    locale: Locale,
    #[validate(required.message("errors.required"))]
    token: String,
    #[validate(required.message("errors.required"), max_length(255).message("errors.too_long"))]
    name: String,
    #[transform(lowercase)]
    #[validate(
        required.message("errors.required"),
        email.message("errors.email"),
        max_length(255).message("errors.too_long"),
    )]
    email: String,
}

pub async fn create(session: Session) -> laravel::Result<Response> {
    if setup::completed().await? {
        let Some(email) = session.get::<String>(COMPLETED_EMAIL) else {
            return Ok(Redirect::to("/login").into_response());
        };

        return Ok(inertia::render("Setup/Create", props! { completedEmail => email }).into_response());
    }

    Ok(inertia::render("Setup/Create", props! { completedEmail => None::<String> }).into_response())
}

pub async fn store(form: ValidRequest<CompleteSetup>) -> laravel::Result<Redirect> {
    let administrator = Administrator {
        name: &form.name,
        email: &form.email,
        locale: form.locale,
    };

    if let Err(rejected) = setup::complete(form.request().ip(), &form.token, administrator).await? {
        return refused(rejected);
    }

    form.request().session()?.flash(COMPLETED_EMAIL, &form.email);

    Ok(Redirect::to("/setup"))
}

/// The login page once setup is complete, the token's error otherwise.
pub fn refused(rejected: Rejected) -> laravel::Result<Redirect> {
    match rejected {
        Rejected::AlreadyComplete => Ok(Redirect::to("/login")),
        Rejected::TooManyAttempts => invalid!(token => "errors.too_many_attempts"),
        Rejected::WrongToken => invalid!(token => "errors.token_invalid"),
    }
}

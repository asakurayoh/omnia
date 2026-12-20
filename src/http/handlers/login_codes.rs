use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::actions::login_codes;
use crate::mail::LOGIN_CODE_MINUTES;
use crate::support;

/// The address the code was sent to, between asking for a code and entering it.
pub const EMAIL: &str = "login.email";

#[laravel::input]
#[validate(anyone)]
pub struct RequestCode {
    #[transform(lowercase)]
    #[validate(
        required.message("errors.required"),
        email.message("errors.email"),
        max_length(255).message("errors.too_long"),
    )]
    email: String,
}

pub async fn create(session: Session) -> laravel::Result<Response> {
    let Some(email) = session.get::<String>(EMAIL) else {
        return Ok(Redirect::to("/login").into_response());
    };

    let resend_in = login_codes::available_in(&email).await?;

    Ok(inertia::render(
        "Auth/VerifyCode",
        props! {
            email,
            expiresInMinutes => LOGIN_CODE_MINUTES,
            resendIn => resend_in.as_secs(),
            honeypot => support::honeypot::fields().await?,
        },
    )
    .into_response())
}

pub async fn store(form: ValidRequest<RequestCode>) -> laravel::Result<Redirect> {
    if login_codes::send(form.request().ip(), &form.email).await?.is_err() {
        invalid!(email => "errors.too_many_attempts");
    }

    form.request().session()?.put(EMAIL, &form.email);

    Ok(Redirect::to("/login/code"))
}

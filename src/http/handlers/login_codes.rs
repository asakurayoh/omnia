use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::actions::login_codes;
use crate::mail::LOGIN_CODE_MINUTES;
use crate::support;

/// The address the code was sent to, between asking for a code and entering it.
pub const EMAIL: &str = "login.email";

/// Code requests allowed per network address, whatever the email, against address scanning.
const REQUESTS_PER_ADDRESS: Limit = Limit::per_hour(30);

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
    if !support::mail::delivers() {
        return Err(laravel::abort(404));
    }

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
        },
    )
    .into_response())
}

pub async fn store(form: ValidRequest<RequestCode>) -> laravel::Result<Redirect> {
    if !support::mail::delivers() {
        return Err(laravel::abort(404));
    }

    let address = format!("login-code-requests:{}", form.request().ip());

    if rate_limit::attempt(&address, REQUESTS_PER_ADDRESS).await?.is_err() {
        invalid!(email => "errors.too_many_attempts");
    }

    login_codes::send(&form.email).await?;

    form.request().session()?.put(EMAIL, &form.email);

    Ok(Redirect::to("/login/code"))
}

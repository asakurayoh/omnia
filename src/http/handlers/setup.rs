use laravel::db;
use laravel::inertia::{self, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::models::{Locale, Setting, User};

/// Wrong tokens allowed per minute and address, so the token can't be guessed.
const TOKEN_ATTEMPTS: Limit = Limit::per_minute(5);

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
    if User::query().exists().await? {
        let Some(email) = session.get::<String>(COMPLETED_EMAIL) else {
            return Ok(Redirect::to("/login").into_response());
        };

        return Ok(inertia::render("Setup/Create", props! { completedEmail => email }).into_response());
    }

    Ok(inertia::render("Setup/Create", props! { completedEmail => None::<String> }).into_response())
}

pub async fn store(form: ValidRequest<CompleteSetup>) -> laravel::Result<Redirect> {
    count_token_attempt(form.request()).await?;

    // Make sure the row exists before locking it...
    let settings = Setting::current().await?;

    let completed = db::transaction(async |_| {
        let mut settings = Setting::query()
            .filter(Setting::id.eq(settings.id))
            .lock_for_update()
            .first_or_fail()
            .await?;

        if User::query().exists().await? {
            return Ok(false);
        }

        if !settings.accepts_setup_token(&form.token) {
            invalid!(token => "errors.token_invalid");
        }

        create!(User {
            name: &form.name,
            email: &form.email,
            email_verified_at: laravel::now(),
            is_admin: true,
        })
        .await?;

        update!(settings {
            locale: form.locale,
            setup_token: None
        })
        .await?;

        Ok(true)
    })
    .await?;

    if !completed {
        return Ok(Redirect::to("/login"));
    }

    form.request().session()?.flash(COMPLETED_EMAIL, &form.email);

    Ok(Redirect::to("/setup"))
}

/// Count a token attempt from this address, checking on "Continue" and on the final submit alike.
pub async fn count_token_attempt(request: &Request) -> laravel::Result<()> {
    if rate_limit::attempt(&format!("setup:{}", request.ip()), TOKEN_ATTEMPTS)
        .await?
        .is_err()
    {
        invalid!(token => "errors.too_many_attempts");
    }

    Ok(())
}

use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::setup;
use crate::models::{Setting, User};

#[laravel::input]
#[validate(anyone)]
pub struct CheckSetupToken {
    #[validate(required.message("errors.required"))]
    token: String,
}

/// Check the setup token on "Continue", so a wrong one is caught before the administrator step. The final submit
/// checks it again.
pub async fn store(form: ValidRequest<CheckSetupToken>) -> laravel::Result<Redirect> {
    if User::query().exists().await? {
        return Ok(Redirect::to("/login"));
    }

    setup::count_token_attempt(form.request()).await?;

    if !Setting::current().await?.accepts_setup_token(&form.token) {
        invalid!(token => "errors.token_invalid");
    }

    Ok(Redirect::to("/setup"))
}

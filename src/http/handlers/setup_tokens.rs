use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::setup;
use crate::http::handlers::setup as setup_pages;

#[laravel::input]
#[validate(anyone)]
pub struct CheckSetupToken {
    #[validate(required.message("errors.required"))]
    token: String,
}

/// Check the setup token on "Continue", so a wrong one is caught before the administrator step. The final submit
/// checks it again.
pub async fn store(form: ValidRequest<CheckSetupToken>) -> laravel::Result<Redirect> {
    if let Err(rejected) = setup::check_token(form.request().ip(), &form.token).await? {
        return setup_pages::refused(rejected);
    }

    Ok(Redirect::to("/setup"))
}

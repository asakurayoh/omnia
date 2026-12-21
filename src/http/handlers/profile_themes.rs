use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Theme, User};

/// The signed-in user's own theme: the route names no user.
#[laravel::input]
#[validate(authenticated)]
pub struct UpdateTheme {
    #[validate(invalid = "errors.invalid")]
    theme: Theme,
}

/// No toast: the page changes at once, and the avatar menu stays open on it.
pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdateTheme>,
) -> laravel::Result<Redirect> {
    update!(user { theme: form.theme }).await?;

    Ok(Redirect::back())
}

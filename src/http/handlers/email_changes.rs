use laravel::auth::Authenticated;
use laravel::lang;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions;
use crate::models::User;
use crate::support::addresses::PROFILE;

#[laravel::input]
#[validate(authenticated)]
pub struct NewEmail {
    #[transform(lowercase)]
    #[validate(
        bail,
        required.message("Fill in this field."),
        max_length(255).message("This text is too long."),
        email.message("This address is not valid.")
    )]
    email: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<NewEmail>,
) -> laravel::Result<Redirect> {
    if form.email == user.email {
        invalid!(email => lang::get!("This is already your address."));
    }
    if let Err(too_soon) = actions::email_changes::request(&user, &form.email).await? {
        invalid!(email => too_soon.explain());
    }

    Ok(Redirect::to(PROFILE.path()))
}

pub async fn destroy(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    actions::email_changes::cancel(&user).await?;

    Ok(Redirect::to(PROFILE.path()))
}

use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::email_changes::{self, Refused};
use crate::models::User;
use crate::support::{self, toast};

pub async fn edit(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let pending_email = email_changes::pending(&user).await?;

    Ok(inertia::render(
        "Profile/Edit",
        props! {
            name => user.name,
            email => user.email,
            pendingEmail => pending_email,
            emailChangeable => support::mail::delivers(),
        },
    ))
}

/// The name changes at once; a new email only once the link sent to it is used.
#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required.message("errors.required"), max_length(255).message("errors.too_long"))]
    name: String,
    #[transform(lowercase)]
    #[validate(
        required.message("errors.required"),
        email.message("errors.email"),
        max_length(255).message("errors.too_long"),
        unique(User::email, ignore = user).message("errors.email_taken"),
    )]
    email: String,
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    let email_changed = form.email != user.email;

    if email_changed {
        if !support::mail::delivers() {
            invalid!(email => "errors.invalid");
        }

        match email_changes::request(&user, &form.email).await? {
            Ok(()) => {}
            Err(Refused::TooManyRequests) => invalid!(email => "errors.too_many_attempts"),
            Err(Refused::Stale) => invalid!(email => "errors.account_changed"),
        }
    }

    update!(user { name: &form.name }).await?;

    if email_changed {
        toast::success_naming("profile.confirmation_sent", &form.email)?;
    } else {
        toast::success("profile.saved")?;
    }

    Ok(Redirect::to("/profile"))
}

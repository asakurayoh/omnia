use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::actions;
use crate::models::{EmailChange, User};
use crate::support::addresses::PROFILE;

pub async fn show(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let pending = EmailChange::pending_of(user.id).await?;
    let devices = actions::sessions::devices(&user, &session.id()).await?;
    head::merge(Head::new().title(lang::get!("My profile")));

    Ok(inertia::render(
        "Profile/Show",
        props! {
            profile => json!({ "name": user.name, "email": user.email }),
            pending_email => pending.map(|change| change.new_email),
            devices => devices,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Profile {
    #[validate(
        required.message("Fill in this field."),
        max_length(255).message("This text is too long."),
        not_regex(r"\p{Cc}").message("This text must fit on one line.")
    )]
    name: String,
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<Profile>,
) -> laravel::Result<Redirect> {
    update!(user { name: &form.name }).await?;

    Ok(Redirect::to(PROFILE.path()))
}

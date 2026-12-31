use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::{inertia, lang};

use crate::actions::space_deletion::{self, WrongName};
use crate::models::{Space, User};
use crate::support::addresses::ADMIN_SPACES;

#[laravel::input]
#[validate(authenticated)]
pub struct Confirmation {
    #[validate(required.message("Fill in this field."))]
    name: String,
}

pub async fn store(
    user: Authenticated<User>,
    space: Space,
    Valid(form): Valid<Confirmation>,
) -> laravel::Result<Redirect> {
    if let Err(WrongName) = space_deletion::delete(&user, &space, &form.name).await? {
        invalid!(name => lang::get!("This isn't the name of the space."));
    }

    inertia::flash("toast", lang::get!("The space is being deleted."))?;

    Ok(Redirect::to(ADMIN_SPACES.path()))
}

pub async fn destroy(user: Authenticated<User>, space: Space) -> laravel::Result<Redirect> {
    let message = if space_deletion::restore(&user, &space).await? {
        lang::get!("The space was restored.")
    } else {
        lang::get!("It is too late to restore this space.")
    };
    inertia::flash("toast", message)?;

    Ok(Redirect::to(ADMIN_SPACES.path()))
}

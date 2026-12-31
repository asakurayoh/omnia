use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::validation::invalid;
use laravel::{inertia, lang};
use serde::Deserialize;
use tenancy::prelude::*;

use crate::actions::memberships::invitations::{self, Refused};
use crate::models::{Role, Space, User};
use crate::rules;
use crate::support::addresses::MEMBERS;

#[laravel::input]
#[validate(authenticated, rules = rules::email)]
pub struct NewInvitation {
    #[transform(lowercase)]
    #[validate(bail, required.message("Fill in this field."))]
    email: String,
    #[validate(required.message("Choose a role."), invalid = "Choose a role.")]
    role: Role,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    space: Current<Space>,
    Valid(form): Valid<NewInvitation>,
) -> laravel::Result<Redirect> {
    if let Err(refused) = invitations::invite(&user, &space, &form.email, form.role).await? {
        invalid!(email => refused.explain());
    }
    inertia::flash("toast", sent(&form.email))?;

    Ok(Redirect::to(MEMBERS.in_space(&space)))
}

#[derive(Deserialize)]
pub struct InvitationParams {
    invitation: Ulid,
}

/// Send it again, with a new link.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    space: Current<Space>,
    Params(params): Params<InvitationParams>,
) -> laravel::Result<Redirect> {
    let message = match invitations::send_again(&user, &space, params.invitation).await? {
        Ok(invitation) => sent(&invitation.email),
        Err(refused) => refused.explain(),
    };
    inertia::flash("toast", message)?;

    Ok(Redirect::to(MEMBERS.in_space(&space)))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    space: Current<Space>,
    Params(params): Params<InvitationParams>,
) -> laravel::Result<Redirect> {
    let message = cancelled(invitations::cancel(&user, &space, params.invitation).await?);
    inertia::flash("toast", message)?;

    Ok(Redirect::to(MEMBERS.in_space(&space)))
}

/// What to tell once an invitation is cancelled, or why it wasn't.
pub fn cancelled(result: Result<(), Refused>) -> String {
    match result {
        Ok(()) => lang::get!("The invitation was cancelled."),
        Err(refused) => refused.explain(),
    }
}

pub fn sent(email: &str) -> String {
    lang::get!("The invitation was sent to :email.", email = email)
}

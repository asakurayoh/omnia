//! The request about a manager, for the manager or the visitor who makes it: see `agreements` for the one it is about.

use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::{inertia, lang};
use tenancy::prelude::*;

use crate::actions::memberships::manager_requests;
use crate::http::handlers::members::MemberParams;
use crate::models::{ManagerChange, Space, User};
use crate::support::addresses::MEMBERS;

#[laravel::input]
#[validate(authenticated)]
pub struct NewRequest {
    #[validate(required.message("Choose a role."), invalid = "Choose a role.")]
    change: ManagerChange,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    space: Current<Space>,
    Params(params): Params<MemberParams>,
    Valid(form): Valid<NewRequest>,
) -> laravel::Result<Redirect> {
    let message = match manager_requests::ask(&user, &space, params.member, form.change).await? {
        Ok(()) => lang::get!("The request was sent."),
        Err(refused) => refused.explain(),
    };
    inertia::flash("toast", message)?;

    Ok(Redirect::to(MEMBERS.in_space(&space)))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    space: Current<Space>,
    Params(params): Params<MemberParams>,
) -> laravel::Result<Redirect> {
    let message = match manager_requests::cancel(&user, &space, params.member).await? {
        Ok(()) => lang::get!("The request was cancelled."),
        Err(refused) => refused.explain(),
    };
    inertia::flash("toast", message)?;

    Ok(Redirect::to(MEMBERS.in_space(&space)))
}

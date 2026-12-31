use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};
use tenancy::prelude::*;

use crate::actions::memberships::{self, Refused, invitations};
use crate::models::{Role, Space, User};
use crate::support::addresses::{MEMBER, MEMBERS, SPACE_INVITATION, SPACE_INVITATIONS};

pub async fn index(Authenticated(user): Authenticated<User>, space: Current<Space>) -> laravel::Result<Page> {
    let members = memberships::members(&space).await?;
    let waiting = invitations::waiting(&space).await?;
    head::merge(Head::new().title(lang::get!("Members")));

    Ok(inertia::render(
        "Spaces/Members",
        props! {
            members => members
                .iter()
                .map(|member| json!({
                    "id": member.id,
                    "name": member.user.name,
                    "email": member.user.email,
                    "role": member.role,
                    "isYou": member.user_id == user.id,
                    "link": MEMBER.in_space_with(&space, member.id),
                }))
                .collect::<Vec<Value>>(),
            invitations => waiting
                .iter()
                .map(|invitation| json!({
                    "id": invitation.id,
                    "email": invitation.email,
                    "role": invitation.role,
                    "expiresAt": invitation.expires_at,
                    "expired": invitation.is_expired(),
                    "link": SPACE_INVITATION.in_space_with(&space, invitation.id),
                }))
                .collect::<Vec<Value>>(),
            links => json!({ "invite": SPACE_INVITATIONS.in_space(&space) }),
        },
    ))
}

#[derive(Deserialize)]
pub struct MemberParams {
    member: u64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewRole {
    #[validate(required.message("Choose a role."), invalid = "Choose a role.")]
    role: Role,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    space: Current<Space>,
    Params(params): Params<MemberParams>,
    Valid(form): Valid<NewRole>,
) -> laravel::Result<Redirect> {
    let changed = memberships::change_role(&user, &space, params.member, form.role).await?;

    done(&space, changed, lang::get!("The role was changed."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    space: Current<Space>,
    Params(params): Params<MemberParams>,
) -> laravel::Result<Redirect> {
    let removed = memberships::remove(&user, &space, params.member).await?;

    done(
        &space,
        removed,
        lang::get!("This person no longer has access to the space."),
    )
}

/// The buttons are hidden for a manager, but the person may have become one since the page was opened.
fn done(space: &Space, result: Result<(), Refused>, message: String) -> laravel::Result<Redirect> {
    let message = match result {
        Ok(()) => message,
        Err(Refused::Gone) => lang::get!("This person is no longer a member."),
        Err(_) => lang::get!("A manager can't be removed or given another role."),
    };
    inertia::flash("toast", message)?;

    Ok(Redirect::to(MEMBERS.in_space(space)))
}

//! The invitation of the first manager of a space. Once someone accepted it, the managers invite the others.

use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::memberships;
use crate::actions::memberships::invitations::{self, Refused};
use crate::http::handlers::space_invitations::{cancelled, sent};
use crate::models::{Invitation, Space, User};
use crate::rules;
use crate::support::addresses::ADMIN_SPACE;

#[laravel::input]
#[validate(authenticated, rules = rules::email)]
pub struct FirstManager {
    #[transform(lowercase)]
    #[validate(bail, required.message("Fill in this field."))]
    email: String,
}

/// Invite someone, instead of the person who was invited before.
pub async fn store(
    user: Authenticated<User>,
    space: Space,
    Valid(form): Valid<FirstManager>,
) -> laravel::Result<Redirect> {
    if let Err(refused) = invitations::invite_first_manager(&user, &space, &form.email).await? {
        invalid!(email => refused.explain());
    }

    back_to(&space, sent(&form.email))
}

/// Send the invitation again, with a new link.
pub async fn update(user: Authenticated<User>, space: Space) -> laravel::Result<Redirect> {
    let message = match waiting(&space).await? {
        Some(invitation) => match invitations::send_again(&user, &space, invitation.id).await? {
            Ok(invitation) => sent(&invitation.email),
            Err(refused) => refused.explain(),
        },
        None => Refused::Gone.explain(),
    };

    back_to(&space, message)
}

pub async fn destroy(user: Authenticated<User>, space: Space) -> laravel::Result<Redirect> {
    let result = match waiting(&space).await? {
        Some(invitation) => invitations::cancel(&user, &space, invitation.id).await?,
        None => Err(Refused::Gone),
    };

    back_to(&space, cancelled(result))
}

async fn waiting(space: &Space) -> laravel::Result<Option<Invitation>> {
    let overviews = memberships::overviews(std::slice::from_ref(space)).await?;

    Ok(overviews.into_iter().find_map(|overview| overview.invitation))
}

fn back_to(space: &Space, message: String) -> laravel::Result<Redirect> {
    inertia::flash("toast", message)?;
    let id = space.id.to_string();

    Ok(Redirect::to(ADMIN_SPACE.with(|_| Some(&id))))
}

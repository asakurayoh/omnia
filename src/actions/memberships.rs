//! Who belongs to a space. PostgreSQL doesn't protect this shared table, nor the invitations, so nothing else reads or
//! writes them, and every function asks for a space or a user.

pub mod invitations;

use std::collections::HashMap;

use laravel::db::{self, Builder};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::journal;
use crate::models::{Invitation, Membership, Role, Space, User};

/// Why a membership can't change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Nobody in the space has this membership, or no longer.
    Gone,
    /// A manager must agree first, which isn't possible yet.
    Manager,
    LastManager,
}

/// What this person may do in the space, or `None` when they don't belong to it.
pub async fn role(user: &User, space: &Space) -> laravel::Result<Option<Role>> {
    let membership = Membership::query()
        .filter(Membership::space_id.eq(space.id) & Membership::user_id.eq(user.id))
        .first()
        .await?;

    Ok(membership.map(|membership| membership.role))
}

/// The spaces of this person, the closed ones too, by name.
pub async fn spaces(user: &User) -> laravel::Result<Vec<Space>> {
    let mut spaces = spaces_of(user).await?.order_by(Space::id).get().await?;
    spaces.sort_by_key(|space| sort_key(&space.name));

    Ok(spaces)
}

pub async fn has_several_spaces(user: &User) -> laravel::Result<bool> {
    Ok(spaces_of(user).await?.count().await? > 1)
}

async fn spaces_of(user: &User) -> laravel::Result<Builder<Space>> {
    let ids = Membership::query()
        .filter(Membership::user_id.eq(user.id))
        .pluck(Membership::space_id)
        .await?;

    Ok(Space::not_deleted().filter(Space::id.is_in(&ids)))
}

/// The members of the space, with their accounts.
pub async fn members(space: &Space) -> laravel::Result<Vec<Membership>> {
    let mut members = Membership::query()
        .filter(Membership::space_id.eq(space.id))
        .order_by(Membership::id)
        .with(Membership::user)
        .get()
        .await?;
    members.sort_by_key(|member| sort_key(&member.user.name));

    Ok(members)
}

/// The accounts of the managers of the space.
pub async fn managers(space: &Space) -> laravel::Result<Vec<User>> {
    let members = members(space).await?;

    Ok(members
        .into_iter()
        .filter(|member| member.role == Role::Manager)
        .map(|member| User::clone(&member.user))
        .collect())
}

pub async fn add(user: &User, space: &Space, role: Role) -> laravel::Result<Membership> {
    create!(Membership {
        space_id: space.id,
        user_id: user.id,
        role: role
    })
    .await
}

/// Who takes care of a space, for the administration.
#[derive(Default)]
pub struct Overview {
    /// The names of the managers.
    pub managers: Vec<String>,
    pub members: usize,
    /// The invitation of the first manager, until the space has one.
    pub invitation: Option<Invitation>,
}

/// The overview of each space, in the same order.
pub async fn overviews(spaces: &[Space]) -> laravel::Result<Vec<Overview>> {
    let ids: Vec<_> = spaces.iter().map(|space| space.id).collect();
    let mut overviews: HashMap<_, Overview> = HashMap::new();

    let members = Membership::query()
        .filter(Membership::space_id.is_in(&ids))
        .with(Membership::user)
        .get()
        .await?;
    for member in members {
        let overview = overviews.entry(member.space_id).or_default();
        overview.members += 1;
        if member.role == Role::Manager {
            overview.managers.push(member.user.name.clone());
        }
    }
    for invitation in invitations::of_managers(&ids).await? {
        let overview = overviews.entry(invitation.space_id).or_default();
        if overview.managers.is_empty() {
            overview.invitation = Some(invitation);
        }
    }

    Ok(ids
        .iter()
        .map(|id| {
            let mut overview = overviews.remove(id).unwrap_or_default();
            overview.managers.sort_by_key(|name| sort_key(name));
            overview
        })
        .collect())
}

/// Change what a member or a reader may do.
pub async fn change_role(by: &User, space: &Space, id: u64, role: Role) -> laravel::Result<Result<(), Refused>> {
    let changed = locked(space, async |space| {
        let Some(mut member) = member(&space, id).await? else {
            return Ok(Err(Refused::Gone));
        };
        if member.role == role {
            return Ok(Ok(None));
        }
        if member.role == Role::Manager {
            return Ok(Err(Refused::Manager));
        }

        let details = json!({
            "name": member.user.name,
            "email": member.user.email,
            "role": { "from": member.role, "to": role },
        });
        update!(member { role: role }).await?;

        Ok(Ok(Some(details)))
    })
    .await?;

    match changed {
        Ok(Some(details)) => journal::record(space, by, "member.role_changed", details).await,
        Ok(None) => {}
        Err(refused) => return Ok(Err(refused)),
    }

    Ok(Ok(()))
}

/// Give a member any role, even if no manager remains. Only the development tools call it.
pub async fn force_role(user: &User, space: &Space, role: Role) -> laravel::Result<()> {
    locked(space, async |space| {
        Membership::query()
            .filter(Membership::space_id.eq(space.id) & Membership::user_id.eq(user.id))
            .update()
            .role(role)
            .await
            .map(drop)
    })
    .await
}

/// Take a member or a reader out of the space.
pub async fn remove(by: &User, space: &Space, id: u64) -> laravel::Result<Result<(), Refused>> {
    let removed = locked(space, async |space| {
        let Some(member) = member(&space, id).await? else {
            return Ok(Err(Refused::Gone));
        };
        if member.role == Role::Manager {
            return Ok(Err(Refused::Manager));
        }

        let details = json!({ "name": member.user.name, "email": member.user.email, "role": member.role });
        // The member may have taken the address of an invitation that still waits...
        let cancelled = invitations::close_for(&space, &member.user.email).await?;
        member.delete().await?;

        Ok(Ok((details, cancelled)))
    })
    .await?;

    let (details, cancelled) = match removed {
        Ok(removed) => removed,
        Err(refused) => return Ok(Err(refused)),
    };
    journal::record(space, by, "member.removed", details).await;
    if let Some(invitation) = cancelled {
        journal::record(space, by, "invitation.cancelled", invitations::details(&invitation)).await;
    }

    Ok(Ok(()))
}

/// Whether the space would keep a manager without this person.
pub async fn can_leave(user: &User, space: &Space) -> laravel::Result<bool> {
    if role(user, space).await? != Some(Role::Manager) {
        return Ok(true);
    }

    Membership::query()
        .filter(Membership::space_id.eq(space.id) & Membership::role.eq(Role::Manager))
        .filter(Membership::user_id.ne(user.id))
        .exists()
        .await
}

pub async fn leave(user: &User, space: &Space) -> laravel::Result<Result<(), Refused>> {
    let left = locked(space, async |space| {
        let Some(role) = role(user, &space).await? else {
            return Ok(Ok(None));
        };
        if !can_leave(user, &space).await? {
            return Ok(Err(Refused::LastManager));
        }
        Membership::query()
            .filter(Membership::space_id.eq(space.id) & Membership::user_id.eq(user.id))
            .delete()
            .await?;

        Ok(Ok(Some(role)))
    })
    .await?;

    match left {
        Ok(Some(role)) => journal::record(space, user, "member.left", json!({ "role": role })).await,
        Ok(None) => {}
        Err(refused) => return Ok(Err(refused)),
    }

    Ok(Ok(()))
}

async fn member(space: &Space, id: u64) -> laravel::Result<Option<Membership>> {
    Membership::query()
        .filter(Membership::space_id.eq(space.id) & Membership::id.eq(id))
        .with(Membership::user)
        .first()
        .await
}

/// Without capitals or accents, so that "Élise" comes before "Zoé".
fn sort_key(name: &str) -> String {
    name.ascii().to_lowercase()
}

/// Run `action` while nobody else can change who belongs to the space, so that it never loses its last manager.
async fn locked<T>(space: &Space, action: impl AsyncFnOnce(Space) -> laravel::Result<T>) -> laravel::Result<T> {
    db::connection("postgres")?
        .transaction(async |_| {
            let space = Space::not_deleted()
                .lock_for_no_key_update()
                .find_or_fail(space.id)
                .await?;

            action(space).await
        })
        .await
}

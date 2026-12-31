//! Who belongs to a space. PostgreSQL doesn't protect this shared table, so nothing else reads or writes it, and every
//! function asks for a space or a user.

use laravel::model::create;

use crate::models::{Membership, Role, Space, User};

/// What this person may do in the space, or `None` when they don't belong to it.
pub async fn role(user: &User, space: &Space) -> laravel::Result<Option<Role>> {
    let membership = Membership::query()
        .filter(Membership::space_id.eq(space.id) & Membership::user_id.eq(user.id))
        .first()
        .await?;

    Ok(membership.map(|membership| membership.role))
}

pub async fn managers(space: &Space) -> laravel::Result<Vec<User>> {
    let ids = Membership::query()
        .filter(Membership::space_id.eq(space.id) & Membership::role.eq(Role::Manager))
        .pluck(Membership::user_id)
        .await?;

    User::query().filter(User::id.is_in(ids)).order_by(User::id).get().await
}

pub async fn add(user: &User, space: &Space, role: Role) -> laravel::Result<Membership> {
    create!(Membership {
        space_id: space.id,
        user_id: user.id,
        role: role
    })
    .await
}

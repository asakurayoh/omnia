use laravel::auth::Authenticated;
use laravel::prelude::*;
use tenancy::Tenantable;

use crate::actions::memberships;
use crate::models::{Role, Space, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewRole {
    /// The one of the space.
    address: String,
    role: Role,
}

/// Give the current user another role in a space that they belong to.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<NewRole>,
) -> laravel::Result<StatusCode> {
    let space = Space::find_by_path(&form.address)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    laravel::abort_if(memberships::role(&user, &space).await?.is_none(), 404)?;
    memberships::force_role(&user, &space, form.role).await?;

    Ok(StatusCode::NO_CONTENT)
}

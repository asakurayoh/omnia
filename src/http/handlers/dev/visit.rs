use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions::visits;
use crate::models::User;

/// Make the hour of the current user's visit pass.
pub async fn destroy(Authenticated(user): Authenticated<User>) -> laravel::Result<StatusCode> {
    visits::expire(&user).await?;

    Ok(StatusCode::NO_CONTENT)
}

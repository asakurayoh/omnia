use laravel::prelude::*;
use laravel::str::Ulid;

use crate::actions::developer;
use crate::models::Space;

#[laravel::input]
#[validate(anyone)]
pub struct Erasure {
    space_id: Ulid,
}

/// Make the 30 days of a space being deleted pass, then erase it as the daily task does.
pub async fn store(Valid(form): Valid<Erasure>) -> laravel::Result<StatusCode> {
    let space = Space::find_or_fail(form.space_id).await?;
    laravel::abort_if(!space.is_being_deleted(), 404)?;
    developer::erase_now(space).await?;

    Ok(StatusCode::NO_CONTENT)
}

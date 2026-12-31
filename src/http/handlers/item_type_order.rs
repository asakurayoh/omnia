use laravel::prelude::*;
use laravel::str::Ulid;
use tenancy::prelude::*;

use crate::actions::item_types;
use crate::models::Space;

#[laravel::input]
#[validate(authenticated)]
pub struct NewOrder {
    /// The IDs of the types, the first one first.
    types: Vec<Ulid>,
}

/// The page saves the order in the background, and stays where it is.
pub async fn update(space: Current<Space>, Valid(form): Valid<NewOrder>) -> laravel::Result<StatusCode> {
    item_types::reorder(&space, &form.types).await?;

    Ok(StatusCode::NO_CONTENT)
}

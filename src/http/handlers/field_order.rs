use laravel::prelude::*;
use laravel::str::Ulid;
use tenancy::prelude::*;

use crate::actions::item_types::fields;
use crate::http::handlers::item_types::ItemTypeParams;
use crate::models::Space;

#[laravel::input]
#[validate(authenticated)]
pub struct NewFieldOrder {
    /// The IDs of the fields, the first one first.
    fields: Vec<Ulid>,
}

/// The page saves the order in the background, and stays where it is.
pub async fn update(
    space: Current<Space>,
    Params(params): Params<ItemTypeParams>,
    Valid(form): Valid<NewFieldOrder>,
) -> laravel::Result<StatusCode> {
    fields::reorder(&space, params.r#type, &form.fields).await?;

    Ok(StatusCode::NO_CONTENT)
}

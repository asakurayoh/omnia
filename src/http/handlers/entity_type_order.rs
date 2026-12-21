use laravel::prelude::*;
use laravel::str::Ulid;

use crate::actions::entity_types;
use crate::models::EntityTypePolicy;

/// The ids of the entity types, in the order the administrator dragged them into.
#[laravel::input]
#[validate(authorize(EntityTypePolicy::manage))]
pub struct UpdateEntityTypeOrder {
    #[validate(distinct.message("errors.invalid"), max_items(1000).message("errors.invalid"))]
    ids: Vec<Ulid>,
}

pub async fn update(Valid(form): Valid<UpdateEntityTypeOrder>) -> laravel::Result<Redirect> {
    entity_types::reorder(&form.ids).await?;

    Ok(Redirect::to("/entity-types"))
}

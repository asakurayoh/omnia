use laravel::prelude::*;

use crate::actions::entity_types;
use crate::models::{EntityType, EntityTypePolicy, PropertyFields};
use crate::support::toast;

/// The whole list of a type's properties, in their new order.
#[laravel::input]
#[validate(authorize(EntityTypePolicy::manage))]
pub struct UpdateEntityTypeProperties {
    #[validate(
        required.message("errors.properties_required"),
        max_items(100).message("errors.invalid")
    )]
    properties: Vec<PropertyFields>,
}

pub async fn update(
    mut entity_type: EntityType,
    Valid(form): Valid<UpdateEntityTypeProperties>,
) -> laravel::Result<Redirect> {
    entity_types::replace_properties(&mut entity_type, form.properties).await?;

    toast::success_naming("types.properties_saved", &entity_type.plural)?;

    Ok(Redirect::to("/entity-types"))
}

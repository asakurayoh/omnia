use laravel::prelude::*;

use crate::actions::entity_types;
use crate::models::{EntityLayoutFields, EntityType, EntityTypePolicy};
use crate::support::toast;

/// The type's whole layout: the slugs of its properties, in their order, and what shows of their entities. An empty list
/// is a layout too, that shows nothing, so only a missing one, or an empty object, is refused.
#[laravel::input]
#[validate(authorize(EntityTypePolicy::manage))]
pub struct UpdateEntityTypeLayout {
    #[validate(required.message("errors.required"))]
    layout: EntityLayoutFields,
}

pub async fn update(
    mut entity_type: EntityType,
    Valid(form): Valid<UpdateEntityTypeLayout>,
) -> laravel::Result<Redirect> {
    entity_types::replace_layout(&mut entity_type, form.layout).await?;

    toast::success_naming("types.layout_saved", &entity_type.plural)?;

    Ok(Redirect::to("/entity-types"))
}

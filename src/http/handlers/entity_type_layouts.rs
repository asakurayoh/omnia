use laravel::prelude::*;

use crate::actions::entity_types;
use crate::models::{EntityType, EntityTypePolicy};
use crate::support::toast;

/// The type's whole layout: the slugs of its properties, in their order. An empty list is a layout too, that shows
/// nothing, so only a missing one is refused.
#[laravel::input]
#[validate(authorize(EntityTypePolicy::manage))]
pub struct UpdateEntityTypeLayout {
    #[validate(present.message("errors.required"), max_items(100).message("errors.invalid"))]
    layout: Vec<String>,
}

pub async fn update(
    mut entity_type: EntityType,
    Valid(form): Valid<UpdateEntityTypeLayout>,
) -> laravel::Result<Redirect> {
    entity_types::replace_layout(&mut entity_type, form.layout).await?;

    toast::success_naming("types.layout_saved", &entity_type.plural)?;

    Ok(Redirect::to("/entity-types"))
}

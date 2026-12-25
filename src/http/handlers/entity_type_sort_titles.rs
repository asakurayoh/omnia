use laravel::prelude::*;

use crate::actions::entity_types;
use crate::models::{EntityType, EntityTypePolicy};
use crate::support::toast;

/// The lines of the type's sort title, their properties named by slug; none for the title, then the subtitle.
#[laravel::input]
#[validate(authorize(EntityTypePolicy::manage))]
pub struct UpdateEntityTypeSortTitle {
    #[serde(default)]
    #[validate(max_items(100).message("errors.invalid"))]
    sort_title: Vec<Vec<String>>,
}

pub async fn update(
    mut entity_type: EntityType,
    Valid(form): Valid<UpdateEntityTypeSortTitle>,
) -> laravel::Result<Redirect> {
    entity_types::replace_sort_title(&mut entity_type, form.sort_title).await?;

    toast::success_naming("types.sort_title_saved", &entity_type.plural)?;

    Ok(Redirect::to("/entity-types"))
}

use laravel::prelude::*;

use crate::actions::entity_types;
use crate::models::{EntityType, EntityTypePolicy, HeaderFields};
use crate::support::toast;

/// The type's whole header, its properties named by slug.
#[laravel::input]
#[validate(authorize(EntityTypePolicy::manage))]
pub struct UpdateEntityTypeHeader {
    #[validate(required.message("errors.required"))]
    header: HeaderFields,
}

pub async fn update(
    mut entity_type: EntityType,
    Valid(form): Valid<UpdateEntityTypeHeader>,
) -> laravel::Result<Redirect> {
    entity_types::replace_header(&mut entity_type, form.header).await?;

    toast::success_naming("types.header_saved", &entity_type.plural)?;

    Ok(Redirect::to("/entity-types"))
}

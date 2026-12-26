use laravel::prelude::*;
use laravel::str::Ulid;

use crate::actions::entity_types;
use crate::models::{AcceptedDeletion, EntityType, EntityTypePolicy, PropertyFields, SentProperties, TypeRuleFields};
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
    /// What the properties require of each other, by slug. Left out, the type keeps its rules.
    #[validate(max_items(100).message("errors.invalid"), invalid = "errors.invalid")]
    validation: Option<Vec<TypeRuleFields>>,
    /// How many entities may lose the values that they associate with those they link to, by property.
    #[serde(default)]
    #[validate(max_items(100).message("errors.invalid"))]
    delete_values: Vec<AcceptedDeletion>,
    /// How many images may go with each gallery that is deleted, by property.
    #[serde(default)]
    #[validate(max_items(100).message("errors.invalid"))]
    delete_images: Vec<AcceptedDeletion>,
    /// The properties, by id, that may leave the headers and the cards of the other types that show them.
    #[serde(default)]
    #[validate(max_items(100).message("errors.invalid"))]
    remove_fields: Vec<Ulid>,
}

pub async fn update(
    mut entity_type: EntityType,
    Valid(form): Valid<UpdateEntityTypeProperties>,
) -> laravel::Result<Redirect> {
    entity_types::replace_properties(
        &mut entity_type,
        SentProperties {
            fields: form.properties,
            validation: form.validation,
        },
        &form.delete_values,
        &form.delete_images,
        &form.remove_fields,
    )
    .await?;

    toast::success_naming("types.properties_saved", &entity_type.plural)?;

    Ok(Redirect::to("/entity-types"))
}

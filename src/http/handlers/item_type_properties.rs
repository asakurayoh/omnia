use laravel::prelude::*;

use crate::actions::item_types;
use crate::models::{AcceptedDeletion, ItemType, ItemTypePolicy, PropertyFields, SentProperties, TypeRuleFields};
use crate::support::toast;

/// The whole list of a type's properties, in their new order.
#[laravel::input]
#[validate(authorize(ItemTypePolicy::manage))]
pub struct UpdateItemTypeProperties {
    #[validate(
        required.message("errors.properties_required"),
        max_items(100).message("errors.invalid")
    )]
    properties: Vec<PropertyFields>,
    /// What the properties require of each other, by slug. Left out, the type keeps its rules.
    #[validate(max_items(100).message("errors.invalid"), invalid = "errors.invalid")]
    validation: Option<Vec<TypeRuleFields>>,
    /// How many items may lose the values that they associate with their entities, by property.
    #[serde(default)]
    #[validate(max_items(100).message("errors.invalid"))]
    delete_values: Vec<AcceptedDeletion>,
    /// How many images may go with each gallery that is deleted, by property.
    #[serde(default)]
    #[validate(max_items(100).message("errors.invalid"))]
    delete_images: Vec<AcceptedDeletion>,
}

pub async fn update(
    mut item_type: ItemType,
    Valid(form): Valid<UpdateItemTypeProperties>,
) -> laravel::Result<Redirect> {
    item_types::replace_properties(
        &mut item_type,
        SentProperties {
            fields: form.properties,
            validation: form.validation,
        },
        &form.delete_values,
        &form.delete_images,
    )
    .await?;

    toast::success_naming("types.properties_saved", &item_type.plural)?;

    Ok(Redirect::to("/item-types"))
}

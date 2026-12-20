use laravel::prelude::*;

use crate::actions::item_types;
use crate::models::{ItemType, ItemTypePolicy, PropertyFields};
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
}

pub async fn update(
    mut item_type: ItemType,
    Valid(form): Valid<UpdateItemTypeProperties>,
) -> laravel::Result<Redirect> {
    item_types::replace_properties(&mut item_type, form.properties).await?;

    toast::success_naming("item_types.properties_saved", &item_type.plural)?;

    Ok(Redirect::to("/item-types"))
}

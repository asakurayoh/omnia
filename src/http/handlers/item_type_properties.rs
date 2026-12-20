use laravel::db;
use laravel::inertia;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{ItemType, ItemTypePolicy, PropertyFields};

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

pub async fn update(item_type: ItemType, Valid(form): Valid<UpdateItemTypeProperties>) -> laravel::Result<Redirect> {
    let name = item_type.plural.clone();
    db::transaction(async move |_| item_type.save_properties(form.properties).await).await?;

    inertia::flash(
        "toast",
        json!({ "type": "success", "message": "item_types.properties_saved", "params": { "name": name } }),
    )?;

    Ok(Redirect::to("/item-types"))
}

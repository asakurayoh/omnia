//! Item types and their properties, each saved in one transaction.

use laravel::db;
use laravel::model::create;

use crate::models::{Gender, ItemType, PropertyFields};

/// A new type with its properties, after the other types.
pub async fn create(
    singular: String,
    plural: String,
    gender: Gender,
    slug: String,
    properties: Vec<PropertyFields>,
) -> laravel::Result<ItemType> {
    let position = ItemType::next_position().await?;

    db::transaction(async move |_| {
        let item_type = create!(ItemType {
            singular,
            plural,
            gender,
            slug,
            position,
        })
        .await?;
        item_type.save_properties(properties).await?;

        Ok(item_type)
    })
    .await
}

/// Make the type's properties match `properties`, in their order; on a validation error, nothing is saved.
pub async fn replace_properties(item_type: &ItemType, properties: Vec<PropertyFields>) -> laravel::Result<()> {
    db::transaction(async move |_| item_type.save_properties(properties).await).await
}

use laravel::prelude::*;

use crate::models::{FrequentEntities, ItemType, ItemTypeProperty, PropertyKind, User};

#[laravel::query]
pub struct Shown {
    /// How many the page already shows.
    #[serde(default)]
    offset: u32,
}

/// The next most frequent entities of a property in the user's items; a property that links to none is a `404`.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    _item_type: ItemType,
    property: ItemTypeProperty,
    Query(shown): Query<Shown>,
) -> laravel::Result<Json<FrequentEntities>> {
    if property.kind != PropertyKind::Entity {
        return Err(laravel::abort(404));
    }

    Ok(Json(FrequentEntities::after(&user, &property, shown.offset).await?))
}

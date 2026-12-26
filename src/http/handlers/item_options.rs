use laravel::prelude::*;
use laravel::str::Ulid;
use serde::Serialize;

use crate::models::{Item, ItemTypeProperty, LinkedItem, User};

/// The ids are texts: an invalid one would be ignored rather than refused.
#[laravel::query]
pub struct ItemSearch {
    /// The property to link to items through, which says their types.
    property: String,
    #[serde(default)]
    search: String,
    /// Those already linked to, and the item itself.
    #[serde(default)]
    except: Vec<Ulid>,
}

#[derive(Serialize)]
pub struct ItemOption {
    id: Ulid,
    #[serde(flatten)]
    item: LinkedItem,
}

/// The user's own items that a property can link to, as its field searches them.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<ItemSearch>,
) -> laravel::Result<Json<Vec<ItemOption>>> {
    let property = match query.property.parse::<Ulid>() {
        Ok(id) => ItemTypeProperty::query().find(id).await?,
        Err(_) => None,
    };
    // One that links to no item has no type.
    let Some(types) = property.and_then(|property| property.linked_item_types) else {
        return Err(laravel::abort(404));
    };
    let items = Item::options(&user, &types, &query.search, &query.except).await?;

    Ok(Json(
        items
            .into_iter()
            .map(|item| ItemOption {
                id: item.id,
                item: item.into(),
            })
            .collect(),
    ))
}

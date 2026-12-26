use std::collections::BTreeSet;

use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::validation::invalid;

use super::bulk_items::BulkItems;
use crate::models::{AtOnce, Item, ItemType, PropertyFilters, SelectedItem, SentFilters, User};

/// The ids are texts: an invalid one would be ignored, and what is selected can then be deleted.
#[laravel::query]
pub struct SelectableItems {
    /// The id of the type of the list, or `all` for that of every item.
    list: String,
    /// The entity whose items the list has, if any.
    entity: Option<String>,
}

/// The ids of the items of a list, on every page, with the filters of its address.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(SelectableItems { list, entity }): Query<SelectableItems>,
    Query(sent): Query<SentFilters>,
) -> laravel::Result<Json<Vec<Ulid>>> {
    let item_type = match list.as_str() {
        "all" => None,
        id => {
            let mut item_type = ItemType::find_or_fail(valid_id("list", id)?).await?;
            item_type.load(ItemType::properties_in_order()).await?;

            Some(item_type)
        }
    };
    let entity = entity.map(|id| valid_id("entity", &id)).transpose()?;
    let filters = match &item_type {
        Some(item_type) => PropertyFilters::read(&sent, &item_type.properties).await?,
        None => PropertyFilters::default(),
    };
    let Some(ids) = Item::ids_of(&user, item_type.map(|item_type| item_type.id), entity, &filters).await? else {
        invalid!("ids" => AtOnce::message());
    };

    Ok(Json(ids))
}

fn valid_id(field: &'static str, id: &str) -> laravel::Result<Ulid> {
    let Ok(id) = id.parse() else {
        invalid!((field) => "errors.invalid");
    };

    Ok(id)
}

/// The items that the page has selected, but for those that are gone or that aren't the user's. The ids are in the body
/// of a `POST`, since an address can't hold that many.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<BulkItems>,
) -> laravel::Result<Json<Vec<SelectedItem>>> {
    let items = Item::owned_among(&user, &BTreeSet::from_iter(form.ids)).get().await?;

    Ok(Json(items.into_iter().map(SelectedItem::from).collect()))
}

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Ulid;
use serde_json::{Value, json};

use crate::models::{ActivityEntry, ActivityFilters, ActivityLogPolicy, EntityType, ItemType, User};

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ActivityFilters>,
) -> laravel::Result<Page> {
    user.authorize(ActivityLogPolicy::view, ()).await?;

    let item_types = ItemType::in_order().get().await?;
    let entity_types = EntityType::in_order().get().await?;
    let filters = filters.known(&item_types, &entity_types);
    let entries = ActivityEntry::page(&filters).await?.appends(&filters);
    let user_names: Vec<_> = User::by_name()
        .await?
        .iter()
        .map(|user| json!({ "id": user.id.to_string(), "name": user.name }))
        .collect();
    let item_type_names: Vec<_> = item_types
        .iter()
        .map(|item_type| type_name(item_type.id, &item_type.plural))
        .collect();
    let entity_type_names: Vec<_> = entity_types
        .iter()
        .map(|entity_type| type_name(entity_type.id, &entity_type.plural))
        .collect();

    Ok(inertia::render(
        "ActivityLog/Index",
        props! {
            entries,
            filters,
            users => user_names,
            itemTypes => item_type_names,
            entityTypes => entity_type_names,
        },
    ))
}

/// A type as the page names it, for its filter and the entries of its properties.
fn type_name(id: Ulid, plural: &str) -> Value {
    json!({ "id": id.to_string(), "plural": plural })
}

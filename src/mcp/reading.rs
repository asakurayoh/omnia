//! What an assistant reads: the types, and the user's items with the filters of the pages.

use laravel::pagination::Paginator;
use laravel::str::Ulid;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::mcp::{Catalog, Refused};
use crate::models::{DateFilters, Days, Entity, EntityType, Item, PropertyFilters, SentFilters, TypeProperty, User};

/// The types and their properties, by the slugs that the other tools take.
pub async fn list_types() -> laravel::Result<Value> {
    let catalog = Catalog::load().await?;
    let slug_of = |id: Option<Ulid>| {
        let id = id?;
        let entity_type = catalog.entity_types.iter().find(|entity_type| entity_type.id == id)?;

        Some(entity_type.slug.as_str())
    };

    Ok(json!({
        "item_types": catalog.item_types.iter().map(|item_type| json!({
            "type": item_type.slug,
            "singular": item_type.singular,
            "plural": item_type.plural,
            "properties": properties(&item_type.properties, slug_of),
        })).collect::<Vec<_>>(),
        "entity_types": catalog.entity_types.iter().map(|entity_type| json!({
            "type": entity_type.slug,
            "singular": entity_type.singular,
            "plural": entity_type.plural,
            "properties": properties(&entity_type.properties, slug_of),
        })).collect::<Vec<_>>(),
    }))
}

fn properties<'a>(properties: &[impl TypeProperty], slug_of: impl Fn(Option<Ulid>) -> Option<&'a str>) -> Vec<Value> {
    properties
        .iter()
        .map(|property| {
            let mut described = json!({
                "property": property.slug(),
                "label": property.label(),
                "kind": property.kind(),
                "required": property.required(),
                "can_filter": property.filterable(),
            });
            if let Some(rules) = property.rules() {
                described["rules"] = json!(rules);
            }
            if let Some(entity_type) = slug_of(property.entity_type()) {
                described["entity_type"] = json!(entity_type);
                described["several"] = json!(property.multiple());
            }
            if let Some(associated) = property.link_value() {
                described["value_of_each_link"] = json!({
                    "label": associated.label,
                    "kind": associated.kind,
                    "required": associated.required,
                    "rules": associated.rules,
                    "entity_type": slug_of(associated.entity_type_id),
                });
            }

            described
        })
        .collect()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchItems {
    #[serde(rename = "type")]
    item_type: Option<String>,
    #[serde(default)]
    filters: Map<String, Value>,
    entity: Option<Ulid>,
    #[serde(default)]
    added: Days,
    #[serde(default)]
    edited: Days,
    page: Option<u64>,
}

pub async fn search_items(user: &User, search: SearchItems) -> laravel::Result<Value> {
    let catalog = Catalog::load().await?;
    let item_type = match &search.item_type {
        Some(slug) => Some(
            catalog
                .item_type(slug)
                .ok_or_else(|| Refused::new(format!("No item type is `{slug}`: `list_types` has them.")))?,
        ),
        None => None,
    };
    let filters = match item_type {
        Some(item_type) => filters(search.filters, &item_type.properties).await?,
        None if search.filters.is_empty() => PropertyFilters::default(),
        None => return Err(Refused::new("`filters` needs a `type`, whose properties it filters.").into()),
    };
    for (name, days) in [("added", &search.added), ("edited", &search.edited)] {
        if !days.is_usable() {
            return Err(Refused::new(format!("`{name}` has a day that no item can have.")).into());
        }
    }
    let dates = DateFilters {
        added: search.added,
        edited: search.edited,
    };

    let page = Item::search(
        user,
        item_type.map(|item_type| item_type.id),
        search.entity,
        &filters,
        &dates,
        search.page.unwrap_or(1).max(1),
    )
    .await?;
    let linked = catalog.linked(page.items(), []).await?;
    let items = page
        .items()
        .iter()
        .map(|item| catalog.item(item, &linked))
        .collect::<laravel::Result<Vec<_>>>()?;

    Ok(answer(&page, "items", items))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadItem {
    id: Ulid,
}

/// Someone else's item answers as if it didn't exist.
pub async fn read_item(user: &User, ReadItem { id }: ReadItem) -> laravel::Result<Value> {
    let Some(item) = Item::first_where(Item::id.eq(id) & Item::user_id.eq(user.id)).await? else {
        return Err(Refused::new(format!("No item of the user has the id {id}.")).into());
    };
    let catalog = Catalog::load().await?;
    let linked = catalog.linked([&item], []).await?;

    catalog.item(&item, &linked)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchEntities {
    #[serde(rename = "type")]
    entity_type: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    filters: Map<String, Value>,
    page: Option<u64>,
}

pub async fn search_entities(search: SearchEntities) -> laravel::Result<Value> {
    let catalog = Catalog::load().await?;
    let slug = &search.entity_type;
    let entity_type: &EntityType = catalog
        .entity_type(slug)
        .ok_or_else(|| Refused::new(format!("No entity type is `{slug}`: `list_types` has them.")))?;
    let filters = filters(search.filters, &entity_type.properties).await?;

    let page = Entity::search(entity_type, &search.title, &filters, search.page.unwrap_or(1).max(1)).await?;
    let linked = catalog.linked([], page.items()).await?;
    let entities = page
        .items()
        .iter()
        .map(|entity| catalog.entity(entity, &linked))
        .collect::<laravel::Result<Vec<_>>>()?;

    Ok(answer(&page, "entities", entities))
}

fn answer<T>(page: &Paginator<T>, name: &str, found: Vec<Value>) -> Value {
    json!({
        "total": page.total(),
        "page": page.current_page(),
        "pages": page.last_page(),
        name: found,
    })
}

/// The filters as the pages read them. A page leaves out those that make no sense; an assistant would then take the
/// answer for what it asked, so here they are refused.
async fn filters(sent: Map<String, Value>, properties: &[impl TypeProperty]) -> laravel::Result<PropertyFilters> {
    let sent: Map<String, Value> = sent
        .into_iter()
        .map(|(slug, value)| (slug, as_in_address(value)))
        .collect();
    let filters = PropertyFilters::read(&SentFilters::from(sent.clone()), properties).await?;
    let read = serde_json::to_value(&filters)?;

    for (slug, value) in &sent {
        let is_read = match (value, read.get(slug)) {
            (Value::Object(sent), Some(Value::Object(read))) => sent.keys().all(|end| read.contains_key(end)),
            (_, read) => read.is_some(),
        };
        if !is_read {
            return Err(Refused::new(format!(
                "The filter `{slug}` can't be used: no such property can filter, or its value doesn't fit. \
                 `list_types` says which can, and the description of this tool how."
            ))
            .into());
        }
    }

    Ok(filters)
}

/// An address only holds texts: `1965` and `true` there are `"1965"` and `"yes"`.
fn as_in_address(value: Value) -> Value {
    match value {
        Value::Bool(true) => "yes".into(),
        Value::Bool(false) => "no".into(),
        Value::Number(number) => number.to_string().into(),
        Value::Object(ends) => ends
            .into_iter()
            .map(|(end, value)| (end, as_in_address(value)))
            .collect(),
        other => other,
    }
}

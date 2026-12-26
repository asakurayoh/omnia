//! Items, entities and their values, as an assistant reads them: by the slugs of their properties, with the title of
//! each entity beside its id.

use laravel::str::Ulid;
use serde_json::{Map, Value, json};

use crate::mcp::review::in_sentence;
use crate::models::{
    Entity, EntityType, Formats, HeadedType, Header, Item, ItemType, Link, LinkedEntities, PropertyKind,
    PropertyValues, TypeProperty, entity_id, entity_ids, gallery_of,
};
use crate::support::invisible::is_invisible;

/// Every type with its properties, and what titles need.
pub struct Catalog {
    pub item_types: Vec<ItemType>,
    pub entity_types: Vec<EntityType>,
    formats: Formats,
}

impl Catalog {
    pub async fn load() -> laravel::Result<Self> {
        Ok(Self {
            item_types: ItemType::ordered().await?,
            entity_types: EntityType::ordered().await?,
            formats: Formats::current().await?,
        })
    }

    pub fn item_type(&self, slug: &str) -> Option<&ItemType> {
        self.item_types.iter().find(|item_type| item_type.slug == slug)
    }

    pub fn entity_type(&self, slug: &str) -> Option<&EntityType> {
        self.entity_types.iter().find(|entity_type| entity_type.slug == slug)
    }

    pub fn type_of(&self, item: &Item) -> laravel::Result<&ItemType> {
        self.item_types
            .iter()
            .find(|item_type| item_type.id == item.item_type_id)
            .ok_or_else(|| laravel::abort(404))
    }

    pub fn type_of_entity(&self, entity: &Entity) -> laravel::Result<&EntityType> {
        self.entity_types
            .iter()
            .find(|entity_type| entity_type.id == entity.entity_type_id)
            .ok_or_else(|| laravel::abort(404))
    }

    /// The entities that `items` and `entities` name, by id.
    pub async fn linked<'a>(
        &self,
        items: impl IntoIterator<Item = &'a Item>,
        entities: impl IntoIterator<Item = &'a Entity>,
    ) -> laravel::Result<LinkedEntities> {
        let mut ids: Vec<Ulid> = Vec::new();
        for item in items {
            ids.extend(entity_ids(&self.type_of(item)?.properties, &item.values));
        }
        for entity in entities {
            ids.extend(entity_ids(&self.type_of_entity(entity)?.properties, &entity.values));
        }

        let mut linked = LinkedEntities::new();
        for entity in Entity::query().filter(Entity::id.is_in(&ids)).get().await? {
            let shown = entity.shown(self.type_of_entity(&entity)?, &self.formats);
            linked.insert(entity.id, shown);
        }

        Ok(linked)
    }

    /// The title of an item, or `None` when it has none.
    pub fn title(&self, item: &Item, linked: &LinkedEntities) -> laravel::Result<Option<String>> {
        Ok(self
            .type_of(item)?
            .heading_of(&item.values, linked, &self.formats)
            .title)
    }

    pub fn item(&self, item: &Item, linked: &LinkedEntities) -> laravel::Result<Value> {
        let item_type = self.type_of(item)?;

        Ok(json!({
            "id": item.id,
            "type": item_type.slug,
            "title": self.title(item, linked)?,
            "values": values(&item_type.properties, &item.values, linked),
            "has_image": item.image.is_some(),
            "added_at": item.created_at,
            "edited_at": item.updated_at,
        }))
    }

    pub fn entity(&self, entity: &Entity, linked: &LinkedEntities) -> laravel::Result<Value> {
        let entity_type = self.type_of_entity(entity)?;

        Ok(json!({
            "id": entity.id,
            "type": entity_type.slug,
            "title": entity.title,
            "values": values(&entity_type.properties, &entity.values, linked),
        }))
    }
}

/// The values by slug, in the shapes that `prepare_changes` takes, but for the title that goes with each entity, and for
/// a gallery, which it doesn't take: only the number of its images.
fn values(properties: &[impl TypeProperty], values: &PropertyValues, linked: &LinkedEntities) -> Map<String, Value> {
    properties
        .iter()
        .filter_map(|property| {
            let value = values.get(&property.id())?;
            let shown = if property.kind() == PropertyKind::Entity {
                Link::in_value(value)
                    .map(|link| {
                        let mut shown = named(link.entity, linked);
                        if let Some(value) = link.value {
                            shown["value"] = match associated_entity(property, &value) {
                                Some(id) => named(id, linked),
                                None => value,
                            };
                        }
                        shown
                    })
                    .collect()
            } else if property.kind() == PropertyKind::Gallery {
                json!({ "images": gallery_of(value).len() })
            } else {
                value.clone()
            };

            Some((property.slug().to_owned(), shown))
        })
        .collect()
}

fn named(id: Ulid, linked: &LinkedEntities) -> Value {
    json!({ "entity": id, "title": title_in(id, linked) })
}

fn title_in(id: Ulid, linked: &LinkedEntities) -> Option<&str> {
    linked.get(&id)?.title.as_deref()
}

/// The entity that a property associates with another one, when that is what it associates.
fn associated_entity(property: &impl TypeProperty, value: &Value) -> Option<Ulid> {
    property
        .link_value()
        .filter(|associated| associated.kind == PropertyKind::Entity)
        .and_then(|_| entity_id(value))
}

/// The value of `property` as a review writes it, on one line, or `None` when it has none.
pub fn value_as_text(property: &impl TypeProperty, values: &PropertyValues, linked: &LinkedEntities) -> Option<String> {
    let value = values.get(&property.id())?;
    if property.kind() != PropertyKind::Entity {
        return Some(as_text(value));
    }

    let name = |id| title_in(id, linked).map_or_else(|| "untitled".to_owned(), one_line);
    let links: Vec<String> = Link::in_value(value)
        .map(|link| match link.value {
            None => name(link.entity),
            Some(value) => {
                let associated = associated_entity(property, &value).map_or_else(|| as_text(&value), name);
                format!("{} ({associated})", name(link.entity))
            }
        })
        .collect();

    Some(links.join(", "))
}

/// Each value of `properties` with the label of its property, but for the one that is the whole title.
pub fn values_as_text(
    header: &Header,
    properties: &[impl TypeProperty],
    values: &PropertyValues,
    linked: &LinkedEntities,
    title: &str,
) -> Vec<String> {
    properties
        .iter()
        .filter_map(|property| Some((property, value_as_text(property, values, linked)?)))
        .filter(|(property, value)| value != title || !header.is_title_of(property.id(), values))
        .map(|(property, value)| format!("{} {value}", in_sentence(&one_line(property.label()))))
        .collect()
}

fn as_text(value: &Value) -> String {
    match value {
        Value::Bool(true) => "yes".into(),
        Value::Bool(false) => "no".into(),
        Value::String(text) => one_line(text),
        Value::Object(address) => {
            let field = |name: &str| address.get(name).and_then(Value::as_str).map(one_line);
            match (field("text"), field("url")) {
                (Some(text), Some(url)) => format!("{text} ({url})"),
                (_, url) => url.unwrap_or_default(),
            }
        }
        other => other.to_string(),
    }
}

/// `text` on one line, with a mark where each line ended, and the code of each character that doesn't show: a value must
/// not be able to look like another change, or like another value.
pub fn one_line(text: &str) -> String {
    let lines: Vec<&str> = text
        .split(['\n', '\r', '\u{b}', '\u{c}', '\u{85}', '\u{2028}', '\u{2029}'])
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();

    let mut shown = String::new();
    for character in lines.join(" ⏎ ").chars() {
        match character {
            '\t' => shown.push(' '),
            _ if is_invisible(character) => shown.push_str(&format!("[U+{:04X}]", u32::from(character))),
            _ => shown.push(character),
        }
    }

    shown
}

#[cfg(test)]
mod tests {
    use super::one_line;

    #[test]
    fn a_text_stays_on_its_line_and_hides_nothing() {
        assert_eq!(
            one_line("Dune\r\n\n**Edit 1 book**\u{2028}- Hyperion"),
            "Dune ⏎ **Edit 1 book** ⏎ - Hyperion"
        );
        assert_eq!(one_line("Dune \u{202e}1984\u{200b}"), "Dune [U+202E]1984[U+200B]");
        assert_eq!(one_line("L’Étranger, 異邦人"), "L’Étranger, 異邦人");
    }
}

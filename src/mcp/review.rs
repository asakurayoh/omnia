//! The text of a review: every change that an assistant prepared, for its user to approve.

use laravel::str::Ulid;

use crate::actions::assistant_reviews::Written;
use crate::mcp::shown::{Catalog, one_line, value_as_text, values_as_text};
use crate::models::{Header, LinkedEntities, PropertyValues, TypeProperty, as_stored_now, entity_ids};

/// What `written` changes, by type. `added_images` and `edited_images` say which of the items take an image.
pub async fn text(
    catalog: &Catalog,
    written: &Written,
    added_images: &[bool],
    edited_images: &[bool],
) -> laravel::Result<String> {
    let edited = written.edits.iter().flat_map(|(before, after)| [before, after]);
    let linked = catalog
        .linked(written.items.iter().chain(edited), &written.entities)
        .await?;
    let mut sections = Vec::new();

    for entity_type in &catalog.entity_types {
        let lines = written
            .entities
            .iter()
            .filter(|entity| entity.entity_type_id == entity_type.id)
            .map(|entity| {
                let title = entity.title.as_deref().map(one_line);
                added(
                    &entity_type.header,
                    &entity_type.properties,
                    &entity.values,
                    &linked,
                    title,
                )
            });
        sections.extend(section(
            "Add",
            &entity_type.singular,
            &entity_type.plural,
            lines.collect(),
        ));
    }

    for item_type in &catalog.item_types {
        let mut lines = Vec::new();
        for (item, has_image) in written.items.iter().zip(added_images) {
            if item.item_type_id != item_type.id {
                continue;
            }
            let title = catalog.title(item, &linked)?.as_deref().map(one_line);
            let mut line = added(&item_type.header, &item_type.properties, &item.values, &linked, title);
            if *has_image {
                line.push_str(", with an image");
            }
            let new = new_entities(catalog, written, &entity_ids(&item_type.properties, &item.values));
            if !new.is_empty() {
                line.push_str(&format!(" ({})", new.join(", ")));
            }
            lines.push(line);
        }
        sections.extend(section("Add", &item_type.singular, &item_type.plural, lines));
    }

    for item_type in &catalog.item_types {
        let mut lines = Vec::new();
        for ((before, after), has_image) in written.edits.iter().zip(edited_images) {
            if after.item_type_id != item_type.id {
                continue;
            }
            let title = catalog.title(before, &linked)?;
            let mut changes = changed(&item_type.properties, &before.values, &after.values, &linked);
            if *has_image {
                changes.push(if before.image.is_some() {
                    "its image is replaced".into()
                } else {
                    "an image is added".into()
                });
            }
            let title = title.as_deref().map_or_else(|| "untitled".to_owned(), one_line);
            lines.push(format!("{title}: {}", changes.join("; ")));
        }
        sections.extend(section("Edit", &item_type.singular, &item_type.plural, lines));
    }

    Ok(sections.join("\n\n"))
}

/// The values that an edit changes, each before and after.
pub fn changed(
    properties: &[impl TypeProperty],
    before: &PropertyValues,
    after: &PropertyValues,
    linked: &LinkedEntities,
) -> Vec<String> {
    let before = as_stored_now(properties, before);

    properties
        .iter()
        .filter(|property| before.get(&property.id()) != after.get(&property.id()))
        .map(|property| {
            let shown = |values| value_as_text(property, values, linked).unwrap_or_else(|| "nothing".into());

            format!(
                "{} {} → {}",
                in_sentence(&one_line(property.label())),
                shown(&before),
                shown(after)
            )
        })
        .collect()
}

fn added(
    header: &Header,
    properties: &[impl TypeProperty],
    values: &PropertyValues,
    linked: &LinkedEntities,
    title: Option<String>,
) -> String {
    let title = title.unwrap_or_else(|| "untitled".into());
    let mut parts = values_as_text(header, properties, values, linked, &title);
    parts.insert(0, title);

    parts.join(", ")
}

/// The entities among `ids` that the same review adds, like “new author: Dan Simmons”.
fn new_entities(catalog: &Catalog, written: &Written, ids: &[Ulid]) -> Vec<String> {
    written
        .entities
        .iter()
        .filter(|entity| ids.contains(&entity.id))
        .filter_map(|entity| {
            let singular = &catalog.type_of_entity(entity).ok()?.singular;
            let title = entity.title.as_deref().map_or_else(|| "untitled".to_owned(), one_line);

            Some(format!("new {}: {title}", in_sentence(&one_line(singular))))
        })
        .collect()
}

fn section(verb: &str, singular: &str, plural: &str, lines: Vec<String>) -> Option<String> {
    let count = lines.len();
    let name = in_sentence(&one_line(if count == 1 { singular } else { plural }));

    (count > 0).then(|| format!("**{verb} {count} {name}**\n- {}", lines.join("\n- ")))
}

/// `name` without the capital that starts it, unless it's an acronym like ISBN.
pub fn in_sentence(name: &str) -> String {
    let mut letters = name.chars();
    match (letters.next(), letters.next()) {
        (Some(first), second) if second.is_none_or(|second| !second.is_uppercase()) => {
            first.to_lowercase().chain(name.chars().skip(1)).collect()
        }
        _ => name.to_owned(),
    }
}

//! Entity types and their properties, each saved in one transaction.

use std::collections::HashSet;

use laravel::db;
use laravel::model::{create, update};
use laravel::str::{self, Ulid};
use laravel::validation::{InvalidInput, invalid};
use serde_json::{Map, json};
use spatie_activitylog::without_logging;

use crate::actions::activity_log::{self, Entry};
use crate::actions::images;
use crate::models::{
    AcceptedDeletion, Entity, EntityLayoutFields, EntityType, EntityTypeProperty, FieldChoices, Gender, HeaderFields,
    ItemType, ItemTypeProperty, LogName, SentProperties, SharedProperty, SortTitle, Titles, TypeRules, named,
    named_fields,
};
use crate::support::messages::naming;

/// What the first step of the wizard names a type with.
pub struct Names {
    pub singular: String,
    pub plural: String,
    pub gender: Gender,
    pub slug: String,
}

/// A new type with its properties, its header and its layout, after the other types. Without a layout, its cards
/// show nothing under their header.
pub async fn create(
    names: Names,
    allows_image: bool,
    has_page: bool,
    mut properties: SentProperties,
    header: HeaderFields,
    layout: Option<EntityLayoutFields>,
) -> laravel::Result<EntityType> {
    let position = EntityType::next_position().await?;

    // The header and the layout name their properties by id: the new properties get theirs now, so the type is
    // created with them.
    let ids: Vec<Ulid> = properties.fields.iter().map(|_| str::ulid()).collect();

    db::transaction(async move |_| {
        let named = named_fields(&properties.fields, &ids);
        let choices = FieldChoices::linked_by(&named).await?;
        // Its title can't need itself: no type links to this one yet.
        let header = header.resolve(&named, &choices)?;
        let layout = match layout {
            Some(layout) => layout.resolve(&named, &choices)?,
            None => None,
        };
        // They come with the type: saving its properties finds them already there.
        let validation = match properties.validation.take() {
            Some(rules) => TypeRules::resolve(rules, &named)?,
            None => None,
        };
        let mut entity_type = create!(EntityType {
            singular: names.singular,
            plural: names.plural,
            gender: names.gender,
            slug: names.slug,
            allows_image,
            has_page,
            position,
            header,
            layout,
            validation,
        })
        .await?;
        entity_type.save_properties(properties, ids, &[], &[]).await?;

        Ok(entity_type)
    })
    .await
}

/// Rename the type, and give its entities an image and a page or not; `None` leaves that as it is. No longer allowing
/// an image deletes theirs, which the type's entry counts. When there are more than `delete_images`, it's refused, with
/// their number as the error on `images`, so that the page asks before sending it again.
pub async fn update(
    entity_type: &mut EntityType,
    names: Names,
    allows_image: Option<bool>,
    has_page: Option<bool>,
    delete_images: u64,
) -> laravel::Result<()> {
    db::transaction(async move |_| {
        // No entity gets an image from here on.
        lock(entity_type).await?;
        let allows_image = allows_image.unwrap_or(entity_type.allows_image);
        let has_page = has_page.unwrap_or(entity_type.has_page);
        let images = if allows_image {
            Vec::new()
        } else {
            Entity::hold_images_of(entity_type.id).await?
        };
        let count = images.len() as u64;
        if count > delete_images {
            invalid!("images" => count.to_string());
        }

        let old = entity_type.clone();
        without_logging(async {
            update!(entity_type {
                singular: names.singular,
                plural: names.plural,
                gender: names.gender,
                slug: names.slug,
                allows_image,
                has_page,
            })
            .await
        })
        .await?;

        let mut logged = Map::new();
        if count > 0 {
            Entity::remove_images_of(entity_type.id).await?;
            logged.insert("images".into(), count.into());
        }
        activity_log::record_event(entity_type, "updated", Some(&old), logged).await?;

        images::delete_after_commit(images).await
    })
    .await
}

/// Make the type's properties match `properties`, in their order; on a validation error, nothing is saved. Each
/// property's change is in the activity log, and a new order gets its own line, since positions aren't logged. A change
/// that deletes the values of more entities than `delete_values` accepts is refused, and so is the deletion of a
/// gallery with more images than `delete_images` does. A property that another type shows, in its header or on its
/// cards, and that is deleted or no longer fits there, leaves them too, which needs the property's id in
/// `remove_fields`. The entities, and the items, get the titles that all this makes.
pub async fn replace_properties(
    entity_type: &mut EntityType,
    properties: SentProperties,
    delete_values: &[AcceptedDeletion],
    delete_images: &[AcceptedDeletion],
    remove_fields: &[Ulid],
) -> laravel::Result<()> {
    db::transaction(async move |_| {
        // Before the entity types, like a save of an item type, so that the two don't block each other.
        ItemType::hold_linking_to(entity_type.id).await?;
        lock_with_others(entity_type).await?;
        let choices = FieldChoices::of([entity_type.id]).await?;
        let saved = entity_type
            .save_properties(properties, [], delete_values, delete_images)
            .await?;
        images::delete_after_commit(saved.deleted_images).await?;
        let mut retitled = forget_fields_gone(entity_type, &choices, remove_fields).await?;

        let titles = Titles::read().await?;
        for (looping, message) in [
            (titles.loop_through(entity_type.id), "errors.header_loop"),
            (titles.sort_loop_through(entity_type.id), "errors.sort_title_loop"),
        ] {
            if let Some(property) = looping {
                let message = naming(message, [property.label.as_str()]);
                invalid!(format!("properties.{}.entity_type_id", property.position) => message);
            }
        }
        if saved.titles || saved.formats {
            retitled.insert(entity_type.id);
        }
        if saved.formats {
            retitled.extend(titles.showing(entity_type.id));
        }
        titles.refresh_types(&retitled).await?;

        if saved.reordered {
            Entry::new(LogName::EntityTypes, "properties_reordered")
                .about(entity_type)
                .with(json!({ "name": entity_type.plural }))
                .record()
                .await?;
        }

        Ok(())
    })
    .await
}

/// Take the fields that were in `choices` and that the type no longer offers out of the headers and the layouts of the
/// item types and of the other entity types. It's refused unless `accepted` has them all, with an error on
/// `shown_fields.<property id>`, so that the page asks before sending it again. Returns the types whose header changed.
async fn forget_fields_gone(
    entity_type: &EntityType,
    choices: &FieldChoices,
    accepted: &[Ulid],
) -> laravel::Result<HashSet<Ulid>> {
    let mut gone = choices.properties();
    for kept in FieldChoices::of([entity_type.id]).await?.properties() {
        gone.remove(&kept);
    }
    if gone.is_empty() {
        return Ok(HashSet::new());
    }

    let item_types = ItemType::hold_linking_to(entity_type.id).await?;
    let entity_types = EntityType::linking_to(entity_type.id).await?;
    let shown = item_types
        .iter()
        .flat_map(ItemType::entity_fields)
        .chain(entity_types.iter().flat_map(EntityType::entity_fields));
    let mut refused = InvalidInput::new();
    for field in shown {
        if gone.contains(&field.property) && !accepted.contains(&field.property) {
            // Once, however many types show it.
            gone.remove(&field.property);
            refused.add(
                format!("shown_fields.{}", field.property),
                "errors.property_in_other_types",
            );
        }
    }
    if !refused.is_empty() {
        return Err(refused.into());
    }

    let mut changed = HashSet::new();
    for mut item_type in item_types {
        if item_type.forget_properties_gone().await? {
            changed.insert(item_type.id);
        }
    }
    for mut entity_type in entity_types {
        if entity_type.forget_properties_gone().await? {
            changed.insert(entity_type.id);
        }
    }

    Ok(changed)
}

/// Replace the type's header, whose properties are named by slug, and give its entities the titles it makes, then
/// theirs to those that show them. A title that would need itself is refused.
pub async fn replace_header(entity_type: &mut EntityType, header: HeaderFields) -> laravel::Result<()> {
    db::transaction(async move |_| {
        lock_with_others(entity_type).await?;
        let properties = entity_type.properties().get().await?;
        let named = named(&properties);
        let header = header.resolve(&named, &FieldChoices::linked_by(&named).await?)?;
        update!(entity_type { header }).await?;

        let titles = Titles::read().await?;
        if let Some(property) = titles.loop_through(entity_type.id) {
            entity_type.header.refuse_loop(property)?;
        }

        titles.refresh_types(&HashSet::from([entity_type.id])).await
    })
    .await
}

/// Replace what the lists of its entities sort by in the order of titles, as `item_types::replace_sort_title` does, then
/// give their new place to those that are sorted by them. A sort title that would need itself is refused.
pub async fn replace_sort_title(entity_type: &mut EntityType, lines: Vec<Vec<String>>) -> laravel::Result<()> {
    db::transaction(async move |_| {
        lock_with_others(entity_type).await?;
        let properties = entity_type.properties().get().await?;
        let sort_title = SortTitle::resolve(lines, &named(&properties))?;
        update!(entity_type { sort_title }).await?;

        let titles = Titles::read().await?;
        if let Some((sort_title, property)) = entity_type
            .sort_title
            .as_ref()
            .zip(titles.sort_loop_through(entity_type.id))
        {
            sort_title.refuse_loop(property)?;
        }

        titles.refresh_types(&HashSet::from([entity_type.id])).await
    })
    .await
}

/// Replace the type's layout, whose properties are named by slug.
pub async fn replace_layout(entity_type: &mut EntityType, layout: EntityLayoutFields) -> laravel::Result<()> {
    db::transaction(async move |_| {
        // Its properties, and those of the types they link to, stay as they are.
        lock_with_others(entity_type).await?;
        let properties = entity_type.properties().get().await?;
        let named = named(&properties);
        let layout = layout.resolve(&named, &FieldChoices::linked_by(&named).await?)?;
        update!(entity_type { layout }).await?;

        Ok(())
    })
    .await
}

/// Delete the type, its properties and its entities, unless a property of an item type or of another entity type links
/// to them or associates them with its entities, or a shared property does, even one that no type uses. The properties
/// go one by one, before the type, so that the activity log records each rather than the database deleting them along
/// with the type. The entities go with the type, by the foreign key: the type's entry gives their number, rather than an
/// entry each, and the files of their images are deleted once it's committed.
pub async fn delete(mut entity_type: EntityType) -> laravel::Result<()> {
    db::transaction(async move |_| {
        lock(&mut entity_type).await?;
        if ItemTypeProperty::linking_to(entity_type.id).exists().await?
            || EntityTypeProperty::linking_to(entity_type.id).exists().await?
        {
            invalid!("entity_type" => "errors.entity_type_in_use");
        }
        if SharedProperty::linking_to(entity_type.id).exists().await? {
            invalid!("entity_type" => "errors.entity_type_in_shared_property");
        }

        let mut images = Entity::hold_images_of(entity_type.id).await?;
        images.extend(Entity::gallery_images_of(entity_type.id).await?);
        entity_type.load_count(EntityType::entities).await?;
        let properties = entity_type.properties().order_by(EntityTypeProperty::position);
        for property in properties.get().await? {
            property.delete().await?;
        }
        entity_type.delete().await?;

        images::delete_after_commit(images).await
    })
    .await
}

/// Read the type again and keep the writes to its entities waiting until the end of the transaction, so that none gets
/// a title from the old header, a value for a property being deleted, an image no longer allowed, nor is left out of
/// the count of a deleted type.
async fn lock(entity_type: &mut EntityType) -> laravel::Result<()> {
    *entity_type = EntityType::query()
        .lock_for_update()
        .find_or_fail(entity_type.id)
        .await?;

    Ok(())
}

/// The same for every entity type, whose titles may depend on each other, in an order that all follow.
async fn lock_with_others(entity_type: &mut EntityType) -> laravel::Result<()> {
    EntityType::lock_all().await?;

    lock(entity_type).await
}

/// Put the types in the order of `ids`; types left out keep their position. The activity log gets one line, since
/// the positions are written without model events.
pub async fn reorder(ids: &[Ulid]) -> laravel::Result<()> {
    db::transaction(async |_| {
        // Before writing them in another order.
        EntityType::lock_all().await?;
        EntityType::reorder(ids).await?;
        Entry::new(LogName::EntityTypes, "reordered").record().await
    })
    .await
}

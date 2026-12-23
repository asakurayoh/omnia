//! Entity types and their properties, each saved in one transaction.

use laravel::db;
use laravel::model::{create, update};
use laravel::str::{self, Ulid};
use laravel::validation::{InvalidInput, invalid};
use serde_json::{Map, json};
use spatie_activitylog::without_logging;

use crate::actions::activity_log::{self, Entry};
use crate::actions::images;
use crate::models::{
    Entity, EntityType, EntityTypeLayout, EntityTypeProperty, FieldChoices, Gender, HeaderFields, ItemType,
    ItemTypeProperty, LogName, PropertyFields, SharedProperty, is_reordered, named, named_fields,
};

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
    properties: Vec<PropertyFields>,
    header: HeaderFields,
    layout: Option<Vec<String>>,
) -> laravel::Result<EntityType> {
    let position = EntityType::next_position().await?;

    // The header and the layout name their properties by id: the new properties get theirs now, so the type is
    // created with them.
    let ids: Vec<Ulid> = properties.iter().map(|_| str::ulid()).collect();

    db::transaction(async move |_| {
        let named = named_fields(&properties, &ids);
        let header = header.resolve(&named, &FieldChoices::default())?;
        let layout = match layout {
            Some(layout) => EntityTypeLayout::resolve(&layout, &named)?,
            None => None,
        };
        let mut entity_type = create!(EntityType {
            singular: names.singular,
            plural: names.plural,
            gender: names.gender,
            slug: names.slug,
            allows_image,
            position,
            header,
            layout,
        })
        .await?;
        entity_type.save_properties(properties, ids).await?;

        Ok(entity_type)
    })
    .await
}

/// Rename the type, and allow its entities an image or not; `None` leaves that as it is. No longer allowing it deletes
/// their images, which the type's entry counts. When there are some, it's refused unless `delete_images`, with their
/// number as the error on `images`, so that the page asks before sending it again.
pub async fn update(
    entity_type: &mut EntityType,
    names: Names,
    allows_image: Option<bool>,
    delete_images: bool,
) -> laravel::Result<()> {
    db::transaction(async move |_| {
        // No entity gets an image from here on.
        lock(entity_type).await?;
        let allows_image = allows_image.unwrap_or(entity_type.allows_image);
        let images = if allows_image {
            Vec::new()
        } else {
            Entity::hold_images_of(entity_type.id).await?
        };
        if !images.is_empty() && !delete_images {
            invalid!("images" => images.len().to_string());
        }

        let old = entity_type.clone();
        without_logging(async {
            update!(entity_type {
                singular: names.singular,
                plural: names.plural,
                gender: names.gender,
                slug: names.slug,
                allows_image,
            })
            .await
        })
        .await?;

        let mut logged = Map::new();
        if !images.is_empty() {
            Entity::remove_images_of(entity_type.id).await?;
            logged.insert("images".into(), images.len().into());
        }
        activity_log::record_event(entity_type, "updated", Some(&old), logged).await?;

        images::delete_after_commit(images).await
    })
    .await
}

/// Make the type's properties match `properties`, in their order; on a validation error, nothing is saved. Each
/// property's change is in the activity log, and a new order gets its own line, since positions aren't logged. A
/// property that an item type shows, in its header or on its cards, and that is deleted or no longer fits there, leaves
/// them too, which needs the property's id in `remove_fields`.
pub async fn replace_properties(
    entity_type: &mut EntityType,
    properties: Vec<PropertyFields>,
    remove_fields: &[Ulid],
) -> laravel::Result<()> {
    db::transaction(async move |_| {
        // Before the entity type, like a save of an item type, so that the two don't block each other.
        ItemType::hold_linking_to(entity_type.id).await?;
        lock(entity_type).await?;
        let before = property_order(entity_type).await?;
        let choices = FieldChoices::of([entity_type.id]).await?;
        entity_type.save_properties(properties, []).await?;
        forget_fields_gone(entity_type, &choices, remove_fields).await?;
        let after = property_order(entity_type).await?;

        if is_reordered(&before, &after) {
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
/// item types. It's refused unless `accepted` has them all, with an error on `item_type_fields.<property id>`, so that
/// the page asks before sending it again.
async fn forget_fields_gone(
    entity_type: &EntityType,
    choices: &FieldChoices,
    accepted: &[Ulid],
) -> laravel::Result<()> {
    let mut gone = choices.properties();
    for kept in FieldChoices::of([entity_type.id]).await?.properties() {
        gone.remove(&kept);
    }
    if gone.is_empty() {
        return Ok(());
    }

    let mut refused = InvalidInput::new();
    let item_types = ItemType::hold_linking_to(entity_type.id).await?;
    for field in item_types.iter().flat_map(ItemType::entity_fields) {
        if gone.contains(&field.property) && !accepted.contains(&field.property) {
            // Once, however many item types show it.
            gone.remove(&field.property);
            refused.add(
                format!("item_type_fields.{}", field.property),
                "errors.property_in_item_types",
            );
        }
    }
    if !refused.is_empty() {
        return Err(refused.into());
    }

    for mut item_type in item_types {
        item_type.forget_properties_gone().await?;
    }

    Ok(())
}

/// Replace the type's header, whose properties are named by slug, and give its entities the titles it makes.
pub async fn replace_header(entity_type: &mut EntityType, header: HeaderFields) -> laravel::Result<()> {
    db::transaction(async move |_| {
        lock(entity_type).await?;
        let properties = entity_type.properties().get().await?;
        let header = header.resolve(&named(&properties), &FieldChoices::default())?;
        update!(entity_type { header }).await?;
        Entity::refresh_titles(entity_type).await?;

        Ok(())
    })
    .await
}

/// Replace the type's layout, whose properties are named by slug.
pub async fn replace_layout(entity_type: &mut EntityType, layout: Vec<String>) -> laravel::Result<()> {
    db::transaction(async move |_| {
        let properties = entity_type.properties().get().await?;
        let layout = EntityTypeLayout::resolve(&layout, &named(&properties))?;
        update!(entity_type { layout }).await?;

        Ok(())
    })
    .await
}

/// Delete the type, its properties and its entities, unless a property of an item type links to them or associates them
/// with its entities, or a shared property does, even one that no type uses. The properties go one by one, before the
/// type, so that the activity log records each rather than the database deleting them along with the type. The entities
/// go with the type, by the foreign key: the type's entry gives their number, rather than an entry each, and the files
/// of their images are deleted once it's committed.
pub async fn delete(mut entity_type: EntityType) -> laravel::Result<()> {
    db::transaction(async move |_| {
        lock(&mut entity_type).await?;
        if ItemTypeProperty::linking_to(entity_type.id).exists().await? {
            invalid!("entity_type" => "errors.entity_type_in_use");
        }
        if SharedProperty::linking_to(entity_type.id).exists().await? {
            invalid!("entity_type" => "errors.entity_type_in_shared_property");
        }

        let images = Entity::hold_images_of(entity_type.id).await?;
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

/// The ids of the type's properties, in their order.
async fn property_order(entity_type: &EntityType) -> laravel::Result<Vec<Ulid>> {
    Ok(entity_type
        .properties()
        .order_by(EntityTypeProperty::position)
        .get()
        .await?
        .into_iter()
        .map(|property| property.id)
        .collect())
}

/// Put the types in the order of `ids`; types left out keep their position. The activity log gets one line, since
/// the positions are written without model events.
pub async fn reorder(ids: &[Ulid]) -> laravel::Result<()> {
    db::transaction(async |_| {
        EntityType::reorder(ids).await?;
        Entry::new(LogName::EntityTypes, "reordered").record().await
    })
    .await
}

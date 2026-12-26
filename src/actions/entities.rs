//! The entities of each type, shared by every user. Each write loads the entity's type with its properties first: the
//! values are checked against them, its header gives the title, and the activity log names them (see
//! `Entity::before_activity_logged`). A save locks every entity type, then the entity, or the one whose
//! image a new one copies, then writes the titles that show it (see `Titles`).

use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::validation::{InvalidInput, invalid};
use serde_json::{Map, Value, json};
use spatie_activitylog::without_logging;

use crate::actions::activity_log::Entry;
use crate::actions::galleries::Galleries;
use crate::actions::images::{self, ImageChange, Regeneration};
use crate::actions::values;
use crate::models::{
    Entity, EntityType, Item, ItemType, LogName, Merge, PropertyValues, SavedView, SentValues, StoredTitles, Titles,
    as_stored_now, gallery_images, without_galleries,
};

/// A new entity of the type `entity_type_id`. Unless `accept_duplicate`, a title that another one already has is
/// refused (see [`refuse_duplicate`]). Without a file in `image`, it gets a copy of the image of the entity
/// `copy_image_from`, or none when its type doesn't allow one. Its galleries can have copies of the images of those of
/// the entity `values.copied_from`.
pub async fn create(
    entity_type_id: Ulid,
    values: SentValues,
    image: ImageChange,
    copy_image_from: Option<Ulid>,
    accept_duplicate: bool,
) -> laravel::Result<Entity> {
    db::transaction(async move |_| {
        let titles = Titles::lock().await?;
        let Some(entity_type) = titles.get(entity_type_id) else {
            invalid!("entity_type_id" => "errors.invalid");
        };
        // Locked where an edit locks its entity, but refused only once the values are right.
        let original = match (&image, copy_image_from) {
            (ImageChange::Keep, Some(id)) if entity_type.allows_image => {
                Some(to_copy(entity_type.id, id).await?.and_then(|entity| entity.image))
            }
            _ => None,
        };
        let original_values = match values.copied_from {
            Some(id) => to_copy(entity_type.id, id).await?.map(|entity| entity.values.0),
            None => None,
        };
        let galleries = Galleries::hold(
            &entity_type.properties,
            &values,
            PropertyValues::new(),
            original_values.unwrap_or_default(),
        )
        .await?;
        let mut values = values::checked(
            &entity_type.properties,
            entity_type.validation.as_ref(),
            values,
            &galleries,
            InvalidInput::new(),
        )
        .await?;
        refuse_image_not_allowed(entity_type, &image)?;
        let image = original.map_or(Ok(image), ImageChange::copy_of)?;
        let StoredTitles { title, sort_title } = titles.of(entity_type, &values).await?;
        if !accept_duplicate {
            refuse_duplicate(entity_type.id, title.as_deref(), None).await?;
        }
        let (image, image_event) = images::apply(image, None).await?;
        let mut logged = images::logged(image_event);
        // On the heap, as every step of a save adds to the stack.
        logged.extend(Box::pin(galleries.apply(&mut values)).await?);

        // The created entity comes back without its type, which the entry names: it's logged once loaded.
        let mut entity = without_logging(async {
            create!(Entity {
                entity_type_id: entity_type.id,
                values,
                title,
                sort_title,
                image,
            })
            .await
        })
        .await?;
        load_type(&mut entity).await?;
        record(&entity, "created", None, logged).await?;

        Ok(entity)
    })
    .await
}

/// An entity of the type, which every user sees, whose images are copied, under a lock that keeps their files in place
/// until the end of the transaction. One of another type is as good as none: its lock could come out of the order of
/// [`Titles`].
async fn to_copy(entity_type: Ulid, id: Ulid) -> laravel::Result<Option<Entity>> {
    Entity::query()
        .filter(Entity::entity_type_id.eq(entity_type))
        .shared_lock()
        .find(id)
        .await
}

/// Replace the entity's values and apply `image` to its image; its type never changes. Unless `accept_duplicate`, a new
/// title that another one already has is refused (see [`refuse_duplicate`]). The items and the entities whose title or
/// subtitle shows this one get theirs too, even when another already has it.
pub async fn update(
    entity: &mut Entity,
    values: SentValues,
    image: ImageChange,
    accept_duplicate: bool,
) -> laravel::Result<()> {
    db::transaction(async move |_| {
        let titles = Titles::lock().await?;
        // Read again once its type is locked: a change of the header may just have given it another title. Locked too,
        // or two edits at once would each replace the same image, and leave the files of one behind.
        *entity = Entity::lock(entity.id).await?;
        load_type(entity).await?;
        let properties = &entity.entity_type.properties;
        let galleries = Galleries::hold(properties, &values, entity.values.0.clone(), PropertyValues::new()).await?;
        let rules = entity.entity_type.validation.as_ref();
        let mut values = values::checked(properties, rules, values, &galleries, InvalidInput::new()).await?;
        refuse_image_not_allowed(&entity.entity_type, &image)?;
        let StoredTitles { title, sort_title } = titles.of(&*entity.entity_type, &values).await?;
        if !accept_duplicate && title != entity.title {
            refuse_duplicate(entity.entity_type_id, title.as_deref(), Some(entity.id)).await?;
        }
        let (image, image_event) = images::apply(image, entity.image.clone()).await?;
        let mut logged = images::logged(image_event);
        // On the heap, as every step of a save adds to the stack.
        logged.extend(Box::pin(galleries.apply(&mut values)).await?);

        let mut old = entity.clone();
        old.values = as_stored_now(&entity.entity_type.properties, &entity.values).into();
        without_logging(async {
            update!(entity {
                values,
                title,
                sort_title,
                image
            })
            .await
        })
        .await?;
        // A header can show other values of the entity than its own title does.
        if entity.values != old.values || entity.title != old.title || entity.sort_title != old.sort_title {
            titles.refresh_showing(entity).await?;
        }
        if logged.is_empty() && without_galleries(&entity.values) == without_galleries(&old.values) {
            return Ok(());
        }
        record(entity, "updated", Some(&old), logged).await
    })
    .await
}

/// Delete the entity, unless an item of any user or another entity links to it. The lock keeps those being saved with it
/// waiting, and waits for them: see `Entity::hold`.
pub async fn delete(entity: Entity) -> laravel::Result<()> {
    db::transaction(async move |_| {
        let mut entity = Entity::query().lock_for_update().find_or_fail(entity.id).await?;
        let ids = [entity.id];
        if !Item::counts_by_entity(&ids, None).await?.is_empty() || !Entity::counts_by_entity(&ids).await?.is_empty() {
            invalid!("entity" => "errors.entity_in_use");
        }

        load_type(&mut entity).await?;
        record(&entity, "deleted", None, Map::new()).await?;
        images::delete_after_commit(entity.images()).await?;
        without_logging(entity.delete()).await
    })
    .await
}

/// The entity `id`, once it can be merged with `entity`: another one of the same type.
pub async fn other_to_merge(entity: &Entity, id: Ulid) -> laravel::Result<Entity> {
    match Entity::find(id).await? {
        Some(other) if other.id != entity.id && other.entity_type_id == entity.entity_type_id => Ok(other),
        _ => invalid!("with" => "errors.entity_to_merge"),
    }
}

/// Merge the entity `other` into `entity`: every link to it, in the items of every user and in the other entities, leads
/// to `entity`, which doesn't change but for its own links to `other`, then `other` is deleted. The activity log has a
/// single entry, about `entity`.
pub async fn merge(entity: Entity, other: Ulid) -> laravel::Result<()> {
    db::transaction(async move |_| {
        // A save locks its type before an item, or an entity, and those it links to: with every type locked, none is
        // under way, so that the two never wait for each other.
        ItemType::lock_all().await?;
        EntityType::lock_all().await?;
        let ids = [entity.id, other];
        Entity::query()
            .filter(Entity::id.is_in(ids))
            .order_by(Entity::id)
            .lock_for_update()
            .get()
            .await?;
        let kept = Entity::find_or_fail(entity.id).await?;
        let deleted = other_to_merge(&kept, other).await?;

        let merge = Merge {
            kept: kept.id,
            deleted: deleted.id,
        };
        let items = Item::merge_links(merge).await?;
        let entities = Entity::merge_links(merge).await?;
        SavedView::merge_links(merge).await?;
        let titles = Titles::read().await?;
        let without_links = Entity::find_or_fail(kept.id).await?;
        if without_links.values != kept.values {
            // The lists may have sorted it by the other one.
            titles.refresh_own(&without_links).await?;
        }
        // Its title is that of those that showed the other one.
        titles.refresh_showing(&kept).await?;

        let mut kept = Entity::find_or_fail(kept.id).await?;
        load_type(&mut kept).await?;
        let entity_type = &kept.entity_type;
        Entry::new(LogName::Entities, "merged")
            .about(&kept)
            .with(json!({
                "title": kept.title,
                "entity_type_id": entity_type.id,
                "singular": entity_type.singular,
                "gender": entity_type.gender,
                "merged": { "title": deleted.title, "singular": entity_type.singular },
                "items_changed": items,
                "entities_changed": entities,
            }))
            .record()
            .await?;
        images::delete_after_commit(deleted.images()).await?;
        without_logging(deleted.delete()).await
    })
    .await
}

/// Make the reduced images of the entity's image again, under a lock that keeps its files in place, as
/// `actions::items::regenerate_image` does.
pub async fn regenerate_image(id: Ulid) -> laravel::Result<Regeneration> {
    db::transaction(async move |_| {
        let entity = Entity::query().shared_lock().find(id).await?;

        images::regenerate(entity.and_then(|entity| entity.image)).await
    })
    .await
}

/// The same for the image `image` of one of its galleries.
pub async fn regenerate_gallery_image(id: Ulid, image: Ulid) -> laravel::Result<Regeneration> {
    db::transaction(async move |_| {
        let entity = Entity::query().shared_lock().find(id).await?;

        images::regenerate(entity.and_then(|entity| gallery_images(&entity.values).find(|kept| kept.id == image))).await
    })
    .await
}

/// Refuse a new image for an entity whose type doesn't allow one.
fn refuse_image_not_allowed(entity_type: &EntityType, image: &ImageChange) -> laravel::Result<()> {
    if !entity_type.allows_image && matches!(image, ImageChange::Replace(_)) {
        invalid!("image" => "errors.invalid");
    }

    Ok(())
}

/// Refuse a title that another entity of the type already has, with that entity's title as the error on `duplicate`, so
/// that the page asks before sending it again with `accept_duplicate`. Untitled entities are never duplicates.
async fn refuse_duplicate(entity_type: Ulid, title: Option<&str>, except: Option<Ulid>) -> laravel::Result<()> {
    if let Some(title) = title
        && let Some(existing) = Entity::same_title(entity_type, title, except).await?
    {
        invalid!("duplicate" => existing);
    }

    Ok(())
}

async fn load_type(entity: &mut Entity) -> laravel::Result<()> {
    entity
        .load(Entity::entity_type.with(EntityType::properties_in_order()))
        .await
}

/// Log the write with the title of the entity, and with the entities it links to and those of its `old` values.
async fn record(entity: &Entity, event: &str, old: Option<&Entity>, images: Map<String, Value>) -> laravel::Result<()> {
    let properties = &entity.entity_type.properties;

    values::record(
        entity,
        event,
        old,
        properties,
        |written| &mut written.values,
        entity.title.as_deref(),
        images,
    )
    .await
}

//! The entities of each type, shared by every user. Each write loads the entity's type with its properties first: the
//! values are checked against them, its header gives the title, and the activity log names them (see
//! `Entity::before_activity_logged`).

use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::validation::invalid;
use spatie_activitylog::without_logging;

use crate::actions::activity_log;
use crate::actions::images::{self, ImageChange, Regeneration};
use crate::models::{Entity, EntityType, EntityTypeProperty, Item, PropertyValues, SentValues, resolve_values};

/// A new entity of the type `entity_type_id`. Unless `accept_duplicate`, a title that another one already has is
/// refused (see [`refuse_duplicate`]).
pub async fn create(
    entity_type_id: Ulid,
    values: SentValues,
    image: ImageChange,
    accept_duplicate: bool,
) -> laravel::Result<Entity> {
    db::transaction(async move |_| {
        let Some(entity_type) = locked_type(entity_type_id).await? else {
            invalid!("entity_type_id" => "errors.invalid");
        };
        let values = checked_values(&entity_type.properties, values)?;
        refuse_image_not_allowed(&entity_type, &image)?;
        let title = entity_type.title_of(&entity_type.properties, &values);
        if !accept_duplicate {
            refuse_duplicate(entity_type.id, title.as_deref(), None).await?;
        }
        let (image, image_event) = images::apply(image, None).await?;

        // The created entity comes back without its type, which the entry names: it's logged once loaded.
        let mut entity = without_logging(async {
            create!(Entity {
                entity_type_id: entity_type.id,
                values,
                title,
                image,
            })
            .await
        })
        .await?;
        load_type(&mut entity).await?;
        activity_log::record_event(&entity, "created", None, images::logged(image_event)).await?;

        Ok(entity)
    })
    .await
}

/// Replace the entity's values and apply `image` to its image; its type never changes. Unless `accept_duplicate`, a new
/// title that another one already has is refused (see [`refuse_duplicate`]).
pub async fn update(
    entity: &mut Entity,
    values: SentValues,
    image: ImageChange,
    accept_duplicate: bool,
) -> laravel::Result<()> {
    db::transaction(async move |_| {
        locked_type(entity.entity_type_id).await?;
        // Read again once its type is locked: a change of the header may just have given it another title. Locked too,
        // or two edits at once would each replace the same image, and leave the files of one behind.
        *entity = Entity::query().lock_for_update().find_or_fail(entity.id).await?;
        load_type(entity).await?;
        let values = checked_values(&entity.entity_type.properties, values)?;
        refuse_image_not_allowed(&entity.entity_type, &image)?;
        let entity_type = &entity.entity_type;
        let title = entity_type.title_of(&entity_type.properties, &values);
        if !accept_duplicate && title != entity.title {
            refuse_duplicate(entity.entity_type_id, title.as_deref(), Some(entity.id)).await?;
        }
        let (image, image_event) = images::apply(image, entity.image.clone()).await?;

        let old = entity.clone();
        without_logging(async { update!(entity { values, title, image }).await }).await?;
        if entity.values == old.values && image_event.is_none() {
            return Ok(());
        }
        activity_log::record_event(entity, "updated", Some(&old), images::logged(image_event)).await
    })
    .await
}

/// Delete the entity, unless an item of any user links to it. The lock keeps the items being saved with it waiting, and
/// waits for them: see `Entity::hold`.
pub async fn delete(entity: Entity) -> laravel::Result<()> {
    db::transaction(async move |_| {
        let mut entity = Entity::query().lock_for_update().find_or_fail(entity.id).await?;
        if !Item::counts_by_entity(&[entity.id]).await?.is_empty() {
            invalid!("entity" => "errors.entity_in_use");
        }

        load_type(&mut entity).await?;
        images::delete_after_commit(entity.image.clone()).await?;
        entity.delete().await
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

fn checked_values(properties: &[EntityTypeProperty], sent: SentValues) -> laravel::Result<PropertyValues> {
    resolve_values(properties, sent.fields, |property, value| {
        let accepts_format = sent.accepted.contains(&property.id.to_string());

        Ok(property.kind.check(value, property.rules.as_ref(), accepts_format)?)
    })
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

/// The type with its properties, which can't change until the end of the transaction: the title would no longer be the
/// one its header gives, nor the image be allowed.
async fn locked_type(id: Ulid) -> laravel::Result<Option<EntityType>> {
    EntityType::query()
        .with(EntityType::properties_in_order())
        .shared_lock()
        .find(id)
        .await
}

async fn load_type(entity: &mut Entity) -> laravel::Result<()> {
    entity
        .load(Entity::entity_type.with(EntityType::properties_in_order()))
        .await
}

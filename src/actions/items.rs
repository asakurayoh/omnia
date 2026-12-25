//! The items of a user's collection. Each write loads the item's type with its properties first: the values are
//! checked against them, its header gives the title, and the activity log names them (see
//! `Item::before_activity_logged`). A save shares the locks on the type, then on the entity types (see `Titles`), then
//! locks the item.

use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::validation::invalid;
use spatie_activitylog::without_logging;

use crate::actions::images::{self, ImageChange, Regeneration};
use crate::actions::values;
use crate::models::{Heading, Image, Item, ItemType, SentValues, Titles, User, as_stored_now};

/// A new item of the type `item_type_id` in the user's collection. Without a file in `image`, it gets a copy of the
/// image of `copy_image_from`, another of the user's items.
pub async fn create(
    user: &User,
    item_type_id: Ulid,
    values: SentValues,
    image: ImageChange,
    copy_image_from: Option<Ulid>,
) -> laravel::Result<Item> {
    db::transaction(async move |_| {
        let Some(item_type) = locked_type(item_type_id).await? else {
            invalid!("item_type_id" => "errors.invalid");
        };
        let titles = Titles::hold().await?;
        // Locked where an edit locks its item, but refused only once the values are right.
        let original = match (&image, copy_image_from) {
            (ImageChange::Keep, Some(id)) => Some(image_to_copy(user, id).await?),
            _ => None,
        };
        let values = values::checked(&item_type.properties, values).await?;
        let Heading { title, subtitle } = titles.heading(&item_type, &values).await?;
        let image = original.map_or(Ok(image), ImageChange::copy_of)?;
        let (image, image_event) = images::apply(image, None).await?;

        let mut item = without_logging(async {
            create!(Item {
                user_id: user.id,
                item_type_id: item_type.id,
                values,
                title,
                subtitle,
                image,
            })
            .await
        })
        .await?;
        load_type(&mut item).await?;
        record(&item, "created", None, image_event).await?;

        Ok(item)
    })
    .await
}

/// The image of an item of the user, under a lock that keeps its files in place until the end of the transaction.
/// Someone else's item is as good as none.
async fn image_to_copy(user: &User, id: Ulid) -> laravel::Result<Option<Image>> {
    let item = Item::query()
        .filter(Item::user_id.eq(user.id))
        .shared_lock()
        .find(id)
        .await?;

    Ok(item.and_then(|item| item.image))
}

/// Replace the item's values, and make `image` to its image; its type never changes.
pub async fn update(item: &mut Item, values: SentValues, image: ImageChange) -> laravel::Result<()> {
    db::transaction(async move |_| {
        ItemType::query().shared_lock().find_or_fail(item.item_type_id).await?;
        let titles = Titles::hold().await?;
        *item = locked(item.id).await?;
        load_type(item).await?;
        let values = values::checked(&item.item_type.properties, values).await?;
        let Heading { title, subtitle } = titles.heading(&*item.item_type, &values).await?;
        let (image, image_event) = images::apply(image, item.image.clone()).await?;

        let mut old = item.clone();
        old.values = as_stored_now(&item.item_type.properties, &item.values).into();
        without_logging(async {
            update!(item {
                values,
                title,
                subtitle,
                image
            })
            .await
        })
        .await?;
        if item.values == old.values && image_event.is_none() {
            return Ok(());
        }
        record(item, "updated", Some(&old), image_event).await
    })
    .await
}

pub async fn delete(item: Item) -> laravel::Result<()> {
    db::transaction(async move |_| {
        let mut item = locked(item.id).await?;
        load_type(&mut item).await?;
        record(&item, "deleted", None, None).await?;
        images::delete_after_commit(item.image.clone()).await?;
        without_logging(item.delete()).await
    })
    .await
}

/// Make the reduced images of the item's image again. Reads the image under a lock that keeps an edit or a deletion of
/// the item waiting: it's the one the item has now, and its files stay until they're made.
pub async fn regenerate_image(id: Ulid) -> laravel::Result<Regeneration> {
    db::transaction(async move |_| {
        let item = Item::query().shared_lock().find(id).await?;

        images::regenerate(item.and_then(|item| item.image)).await
    })
    .await
}

/// The type with its properties, which can't change until the end of the transaction, since `replace_properties` locks
/// the type: the values are checked against them.
async fn locked_type(id: Ulid) -> laravel::Result<Option<ItemType>> {
    ItemType::query()
        .with(ItemType::properties_in_order())
        .shared_lock()
        .find(id)
        .await
}

/// The item as it is, which can't change until the end of the transaction: two edits at once would each replace the
/// same image, and leave the files of one behind.
async fn locked(id: Ulid) -> laravel::Result<Item> {
    Item::query().lock_for_update().find_or_fail(id).await
}

async fn load_type(item: &mut Item) -> laravel::Result<()> {
    item.load(Item::item_type.with(ItemType::properties_in_order())).await
}

/// Log the write with the title of the item, and with the entities it has and those of its `old` values.
async fn record(
    item: &Item,
    event: &str,
    old: Option<&Item>,
    image_event: Option<&'static str>,
) -> laravel::Result<()> {
    let properties = &item.item_type.properties;

    values::record(
        item,
        event,
        old,
        properties,
        |written| &written.values,
        item.title.as_deref(),
        image_event,
    )
    .await
}

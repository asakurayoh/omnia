//! The items of a user's collection. Each write loads the item's type with its properties first: the values are
//! checked against them, its header gives the title, and the activity log names them (see
//! `Item::before_activity_logged`). A save shares the locks on the item types, then on the entity types (see `Titles`),
//! then locks the item with those it links to (see `item_links`). What changes several items takes the same locks, each
//! kind in the order of the ids.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::validation::{InvalidInput, invalid};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use spatie_activitylog::without_logging;

use crate::actions::galleries::Galleries;
use crate::actions::images::{self, ImageChange, Regeneration};
use crate::actions::item_links::{self, Linking, Unlinking};
use crate::actions::values;
use crate::models::{
    Item, ItemType, PropertyKind, PropertyValues, SentValues, StoredTitles, Titles, User, as_stored_now,
    gallery_images, without_galleries,
};

/// What an edit of several items does to their property.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PropertyAction {
    /// Links to more entities, after those that each item has.
    Add,
    Replace,
    Empty,
}

/// The same change for several items.
pub struct PropertyEdit {
    /// The property of their type or, when they are of several, the shared property that their types use.
    pub property: Ulid,
    pub action: PropertyAction,
    /// The value to add or to replace theirs with, under the id of `property`.
    pub values: SentValues,
}

/// A new item of the type `item_type_id` in the user's collection. Without a file in `image`, it gets a copy of the
/// image of `copy_image_from`, another of the user's items. Its galleries can have copies of the images of those of
/// `values.copied_from`, the same way, and it can link to the same items.
pub async fn create(
    user: &User,
    item_type_id: Ulid,
    mut values: SentValues,
    image: ImageChange,
    copy_image_from: Option<Ulid>,
) -> laravel::Result<Item> {
    db::transaction(async move |_| {
        item_links::hold_types().await?;
        let item_type = ItemType::query().with(ItemType::properties_in_order());
        let Some(item_type) = item_type.find(item_type_id).await? else {
            invalid!("item_type_id" => "errors.invalid");
        };
        let titles = Titles::hold().await?;
        let copy_image_from = copy_image_from.filter(|_| matches!(image, ImageChange::Keep));
        let copied = [copy_image_from, values.copied_from].into_iter().flatten().collect();
        // Its images stay where they are until the end of the transaction. An image that can't be copied is refused
        // only once the values are right.
        let linking = Linking::hold(user.id, &item_type.properties, &mut values, None, copied).await?;
        let original = copy_image_from.map(|id| linking.copied(Some(id)).and_then(|item| item.image.clone()));
        let original_values = linking.copied(values.copied_from).map(|item| item.values.0.clone());
        let galleries = Galleries::hold(
            &item_type.properties,
            &values,
            PropertyValues::new(),
            original_values.unwrap_or_default(),
        )
        .await?;
        let errors = linking.errors(&item_type.properties);
        let mut values = values::checked(
            &item_type.properties,
            item_type.validation.as_ref(),
            values,
            &galleries,
            errors,
        )
        .await?;
        let StoredTitles { title, sort_title } = titles.of(&item_type, &values).await?;
        let image = original.map_or(Ok(image), ImageChange::copy_of)?;
        let (image, image_event) = images::apply(image, None).await?;
        let mut logged = images::logged(image_event);
        // On the heap, as every step of a save adds to the stack.
        logged.extend(Box::pin(galleries.apply(&mut values)).await?);

        let mut item = without_logging(async {
            create!(Item {
                user_id: user.id,
                item_type_id: item_type.id,
                values,
                title,
                sort_title,
                image,
            })
            .await
        })
        .await?;
        load_type(&mut item).await?;
        logged.extend(Box::pin(linking.apply(&item, &item_type.properties)).await?);
        record(&item, "created", None, logged).await?;

        Ok(item)
    })
    .await
}

/// Replace the item's values, and make `image` to its image; its type never changes.
pub async fn update(item: &mut Item, mut values: SentValues, image: ImageChange) -> laravel::Result<()> {
    db::transaction(async move |_| {
        item_links::hold_types().await?;
        let titles = Titles::hold().await?;
        // Gone with its type, maybe, before the locks.
        *item = Item::find_or_fail(item.id).await?;
        load_type(item).await?;
        let linking = Linking::hold(
            item.user_id,
            &item.item_type.properties,
            &mut values,
            Some(item.id),
            BTreeSet::new(),
        )
        .await?;
        *item = locked(item.id).await?;
        load_type(item).await?;
        let properties = &item.item_type.properties;
        let galleries = Galleries::hold(properties, &values, item.values.0.clone(), PropertyValues::new()).await?;
        let rules = item.item_type.validation.as_ref();
        let values = values::checked(properties, rules, values, &galleries, linking.errors(properties)).await?;
        write(item, values, &titles, image, galleries, Some(linking)).await
    })
    .await
}

/// Give the item `values`, once checked, with the title they make, the images of `galleries`, and make `image` to its
/// image, and the links of `linking`, or keep its own without. The caller holds the locks, and has loaded its type. A
/// new order of the images alone has no entry.
async fn write(
    item: &mut Item,
    mut values: PropertyValues,
    titles: &Titles,
    image: ImageChange,
    galleries: Galleries,
    linking: Option<Linking>,
) -> laravel::Result<()> {
    let StoredTitles { title, sort_title } = titles.of(&*item.item_type, &values).await?;
    let (image, image_event) = images::apply(image, item.image.clone()).await?;
    let mut logged = images::logged(image_event);
    logged.extend(Box::pin(galleries.apply(&mut values)).await?);

    let mut old = item.clone();
    old.values = as_stored_now(&item.item_type.properties, &item.values).into();
    without_logging(async {
        update!(item {
            values,
            title,
            sort_title,
            image
        })
        .await
    })
    .await?;
    if let Some(linking) = linking.filter(Linking::changes_links) {
        // A change of the links alone is an edit too, though none of the columns changes.
        without_logging(async {
            update!(item {
                updated_at: laravel::now()
            })
            .await
        })
        .await?;
        logged.extend(Box::pin(linking.apply(item, &item.item_type.properties)).await?);
    }
    if logged.is_empty() && without_galleries(&item.values) == without_galleries(&old.values) {
        return Ok(());
    }
    record(item, "updated", Some(&old), logged).await
}

/// Make the same change to one property of several items of the user, or to none of them. Only its value is checked: the
/// others stay as they are, even those that a change of their type no longer accepts. The errors are under
/// `values.<edit.property>`, whichever type refuses it. An item that would break a rule between the properties of its
/// type refuses it for all, with an error on `rules.<item type id>.<position>`: the page writes the sentence of the
/// rule.
pub async fn update_many(user: &User, ids: &BTreeSet<Ulid>, edit: PropertyEdit) -> laravel::Result<()> {
    db::transaction(async move |_| {
        let (titles, items) = lock_many(user, ids).await?;
        let types: BTreeMap<Ulid, &ItemType> = items.iter().map(|item| (item.item_type_id, &*item.item_type)).collect();
        let mut changes = HashMap::new();
        for (id, item_type) in types {
            changes.insert(id, checked_change(&edit, item_type).await?);
        }

        let mut edited = Vec::with_capacity(items.len());
        let mut broken = BTreeSet::new();
        for item in items {
            let (property, value) = &changes[&item.item_type_id];
            let current = as_stored_now(&item.item_type.properties, &item.values);
            let mut values = current.clone();
            match (edit.action, value) {
                (PropertyAction::Add, Some(added)) => add_links(&mut values, *property, added),
                (_, Some(value)) => {
                    values.insert(*property, value.clone());
                }
                (_, None) => {
                    values.remove(property);
                }
            }
            if let Some(rules) = &item.item_type.validation {
                broken.extend(rules.broken(&values).map(|position| (item.item_type_id, position)));
            }
            if values != current {
                edited.push((item, values));
            }
        }
        let mut refused = InvalidInput::new();
        for (item_type, position) in broken {
            refused.add(format!("rules.{item_type}.{position}"), "errors.items_break_rule");
        }
        if !refused.is_empty() {
            return Err(refused.into());
        }

        for (mut item, values) in edited {
            let galleries = Galleries::kept(&item.values);
            Box::pin(write(&mut item, values, &titles, ImageChange::Keep, galleries, None)).await?;
        }

        Ok(())
    })
    .await
}

/// The property of the type that the edit is about, and the value to add or to set, `None` to empty it.
async fn checked_change(edit: &PropertyEdit, item_type: &ItemType) -> laravel::Result<(Ulid, Option<Value>)> {
    let Some(property) = item_type
        .properties
        .iter()
        .find(|property| property.id == edit.property || property.shared_property_id == Some(edit.property))
    else {
        invalid!("property_id" => "errors.property_not_common");
    };
    // The same images can't be in several items, and links are made one item at a time.
    if matches!(property.kind, PropertyKind::Gallery | PropertyKind::Item) {
        invalid!("property_id" => "errors.invalid");
    }
    if edit.action == PropertyAction::Add && !property.multiple {
        invalid!("action" => "errors.invalid");
    }

    // Under the id that the form knows, that of a shared property included.
    let mut asked = property.clone();
    asked.id = edit.property;
    asked.required |= edit.action != PropertyAction::Empty;
    let mut values = values::checked(
        &[asked],
        None,
        edit.values.clone(),
        &Galleries::default(),
        InvalidInput::new(),
    )
    .await?;

    Ok((property.id, values.remove(&edit.property)))
}

/// Add the links that the property doesn't have yet, after its own.
fn add_links(values: &mut PropertyValues, property: Ulid, added: &Value) {
    let mut links = values
        .get(&property)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let missing: Vec<Value> = added
        .as_array()
        .into_iter()
        .flatten()
        .filter(|link| !links.contains(link))
        .cloned()
        .collect();
    links.extend(missing);
    values.insert(property, links.into());
}

/// Delete an item, with its links: the items that lose one get an entry for it.
pub async fn delete(item: Item) -> laravel::Result<()> {
    db::transaction(async move |_| delete_held(item.user_id, &BTreeSet::from([item.id]), || laravel::abort(404)).await)
        .await
}

/// Delete several items of the user, or none of them.
pub async fn delete_many(user: &User, ids: &BTreeSet<Ulid>) -> laravel::Result<()> {
    db::transaction(async move |_| delete_held(user.id, ids, items_gone).await).await
}

/// Delete the items `ids` of the user, or fail with `gone` when one isn't there. A deletion takes the locks of a save
/// too: whoever changes a type or an entity writes many items at once, in any order, and the two would block each
/// other.
async fn delete_held(user: u64, ids: &BTreeSet<Ulid>, gone: impl FnOnce() -> laravel::Error) -> laravel::Result<()> {
    item_links::hold_types().await?;
    // The titles stay as they are.
    let _titles = Titles::hold().await?;
    let unlinking = Unlinking::hold(user, ids).await?;
    if unlinking.items.len() != ids.len() {
        return Err(gone());
    }
    for item in &unlinking.items {
        record(item, "deleted", None, Map::new()).await?;
    }
    let images: Vec<_> = unlinking.items.iter().flat_map(Item::images).collect();
    images::delete_after_commit(images).await?;
    Item::query().filter(Item::id.is_in(ids)).delete().await?;

    Box::pin(unlinking.record_losses()).await
}

fn items_gone() -> laravel::Error {
    InvalidInput::new().with("ids", "errors.items_gone").into()
}

/// Lock several items of the user, each with its type and its properties, to change their values but not their links.
/// Refuses them all when one is gone, or someone else's, without telling which.
async fn lock_many(user: &User, ids: &BTreeSet<Ulid>) -> laravel::Result<(Titles, Vec<Item>)> {
    // An item never changes type.
    let types: BTreeSet<Ulid> = Item::owned_among(user, ids)
        .pluck(Item::item_type_id)
        .await?
        .into_iter()
        .collect();
    ItemType::query()
        .filter(ItemType::id.is_in(&types))
        .order_by(ItemType::id)
        .shared_lock()
        .get()
        .await?;
    let titles = Titles::hold().await?;
    let items = Item::owned_among(user, ids)
        .with(Item::item_type.with(ItemType::properties_in_order()))
        .lock_for_update()
        .get()
        .await?;
    if items.len() != ids.len() {
        return Err(items_gone());
    }

    Ok((titles, items))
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

/// The same for the image `image` of one of its galleries.
pub async fn regenerate_gallery_image(id: Ulid, image: Ulid) -> laravel::Result<Regeneration> {
    db::transaction(async move |_| {
        let item = Item::query().shared_lock().find(id).await?;

        images::regenerate(item.and_then(|item| gallery_images(&item.values).find(|kept| kept.id == image))).await
    })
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
async fn record(item: &Item, event: &str, old: Option<&Item>, images: Map<String, Value>) -> laravel::Result<()> {
    let properties = &item.item_type.properties;

    values::record(
        item,
        event,
        old,
        properties,
        |written| &mut written.values,
        item.title.as_deref(),
        images,
    )
    .await
}

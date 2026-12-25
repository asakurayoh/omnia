//! Item types and their properties, each saved in one transaction.

use std::collections::{BTreeSet, HashSet};

use laravel::db;
use laravel::model::{create, update};
use laravel::str::{self, Ulid};
use laravel::validation::invalid;
use serde_json::json;
use spatie_activitylog::without_logging;

use crate::actions::activity_log::Entry;
use crate::actions::images;
use crate::models::{
    AcceptedDeletion, FieldChoices, Gender, HeaderFields, Item, ItemType, ItemTypeProperty, LayoutFields,
    LinkedItemTypes, LogName, PropertyFields, SentProperties, SharedProperty, SortTitle, Titles, TypeRules, named,
    named_fields,
};
use crate::support::messages::naming;

/// A new type with its properties, its header and its layout, after the other types. Without a layout, its cards
/// show nothing under their header.
pub async fn create(
    singular: String,
    plural: String,
    gender: Gender,
    slug: String,
    mut properties: SentProperties,
    header: HeaderFields,
    layout: Option<LayoutFields>,
) -> laravel::Result<ItemType> {
    let position = ItemType::next_position().await?;

    // The header and the layout name their properties by id: the new properties get theirs now, so the type is
    // created with them.
    let ids: Vec<Ulid> = properties.fields.iter().map(|_| str::ulid()).collect();

    db::transaction(async move |_| {
        SharedProperty::hold(&properties.fields).await?;
        ItemType::hold(&linked_types(&properties.fields)).await?;
        SharedProperty::fill(&mut properties.fields, &[]).await?;
        let named = named_fields(&properties.fields, &ids);
        let choices = FieldChoices::linked_by(&named).await?;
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
        let mut item_type = create!(ItemType {
            singular,
            plural,
            gender,
            slug,
            position,
            header,
            layout,
            validation,
        })
        .await?;
        item_type.save_properties(properties, ids, &[], &[]).await?;

        Ok(item_type)
    })
    .await
}

/// Make the type's properties match `properties`, in their order; on a validation error, nothing is saved. The items
/// get the titles that all this makes. Each property's change is in the activity log, and a new order gets its own
/// line, since positions aren't logged. A change that deletes the values associated with entities in more items, of
/// every user, than `delete_values` accepts is refused, and so is the deletion of a gallery with more images than
/// `delete_images` does.
pub async fn replace_properties(
    item_type: &mut ItemType,
    properties: SentProperties,
    delete_values: &[AcceptedDeletion],
    delete_images: &[AcceptedDeletion],
) -> laravel::Result<()> {
    db::transaction(async move |_| {
        SharedProperty::hold(&properties.fields).await?;
        // Keeps the items being saved waiting: none gets a value that the new properties would refuse. The types that
        // they link to can't be deleted either.
        let mut held = linked_types(&properties.fields);
        held.push(item_type.id);
        ItemType::hold(&held).await?;
        lock(item_type).await?;

        let saved = item_type
            .save_properties(properties, [], delete_values, delete_images)
            .await?;
        images::delete_after_commit(saved.deleted_images).await?;
        if saved.titles || saved.formats {
            Titles::hold()
                .await?
                .refresh_types(&HashSet::from([item_type.id]))
                .await?;
        }
        if saved.reordered {
            Entry::new(LogName::ItemTypes, "properties_reordered")
                .about(item_type)
                .with(json!({ "name": item_type.plural }))
                .record()
                .await?;
        }

        Ok(())
    })
    .await
}

/// Replace the type's header, whose properties are named by slug, and give its items the titles it makes.
pub async fn replace_header(item_type: &mut ItemType, header: HeaderFields) -> laravel::Result<()> {
    db::transaction(async move |_| {
        // Keeps the properties it names as they are, and those of the entity types they link to.
        lock(item_type).await?;
        let properties = item_type.properties().get().await?;
        let named = named(&properties);
        let header = header.resolve(&named, &FieldChoices::linked_by(&named).await?)?;
        update!(item_type { header }).await?;

        Titles::hold()
            .await?
            .refresh_types(&HashSet::from([item_type.id]))
            .await
    })
    .await
}

/// Replace what the lists of its items sort by in the order of titles, whose lines name its properties by slug, and give
/// the items their new place. Without a line that has a property, it's the title, then the subtitle.
pub async fn replace_sort_title(item_type: &mut ItemType, lines: Vec<Vec<String>>) -> laravel::Result<()> {
    db::transaction(async move |_| {
        lock(item_type).await?;
        let properties = item_type.properties().get().await?;
        let sort_title = SortTitle::resolve(lines, &named(&properties))?;
        update!(item_type { sort_title }).await?;

        Titles::hold()
            .await?
            .refresh_types(&HashSet::from([item_type.id]))
            .await
    })
    .await
}

/// Replace the type's layout, whose properties are named by slug.
pub async fn replace_layout(item_type: &mut ItemType, layout: LayoutFields) -> laravel::Result<()> {
    db::transaction(async move |_| {
        // As for the header: its properties, and those of the entity types they link to, stay as they are.
        lock(item_type).await?;
        let properties = item_type.properties().get().await?;
        let named = named(&properties);
        let layout = layout.resolve(&named, &FieldChoices::linked_by(&named).await?)?;
        update!(item_type { layout }).await?;

        Ok(())
    })
    .await
}

/// The item types that the properties of a form name, for those that link to items.
pub(super) fn linked_types(properties: &[PropertyFields]) -> Vec<Ulid> {
    properties
        .iter()
        .filter_map(|property| property.linked_item_types.as_ref())
        .flat_map(LinkedItemTypes::named)
        .copied()
        .collect()
}

/// Delete the type, its properties and its items, of every user. The properties go one by one, before the type, so that
/// the activity log records each rather than the database deleting them along with the type. The items go with the
/// type, by the foreign key: the type's entry gives their number, rather than an entry each. The files of their images
/// go once it's committed. The links to its items go too, and the properties that link to several types no longer name
/// it: it's refused when a property of another type, or a shared one that none uses, links to it alone. One that only
/// this type uses goes with it.
pub async fn delete(mut item_type: ItemType) -> laravel::Result<()> {
    db::transaction(async move |_| {
        // Any of them can name it.
        let shared = SharedProperty::lock_all().await?;
        ItemType::lock_all().await?;
        // Keeps the items being saved waiting: none gets another image after these are read.
        lock(&mut item_type).await?;
        let own = stop_linking_to(&item_type, shared).await?;
        images::delete_after_commit(Item::images_of(item_type.id).await?).await?;

        item_type.load_count(ItemType::items).await?;
        for property in item_type.properties().get().await? {
            property.delete().await?;
        }
        for shared in own {
            shared.delete().await?;
        }
        item_type.delete().await?;

        Ok(())
    })
    .await
}

/// Take a type about to be deleted off the properties of the others that link to its items. The change of a shared
/// property is one entry of the activity log, as usual. Returns the shared ones that only this type uses and that would
/// link to nothing.
async fn stop_linking_to(item_type: &ItemType, shared: Vec<SharedProperty>) -> laravel::Result<Vec<SharedProperty>> {
    let id = item_type.id;
    let properties = ItemTypeProperty::query()
        .filter(ItemTypeProperty::item_type_id.ne(id))
        .filter(ItemTypeProperty::linked_item_types.is_not_null())
        .get()
        .await?;
    let is_alone = |types: Option<&LinkedItemTypes>| types.is_some_and(|types| types.without(id).is_none());

    let linking: BTreeSet<Ulid> = properties
        .iter()
        .filter(|property| is_alone(property.linked_item_types.as_ref()))
        .map(|property| property.item_type_id)
        .collect();
    if !linking.is_empty() {
        let names = ItemType::in_order()
            .filter(ItemType::id.is_in(linking))
            .pluck(ItemType::plural)
            .await?;
        invalid!("item_type" => naming("errors.item_type_in_use", names.iter().map(String::as_str)));
    }
    // No other type uses one that links to this one alone.
    let used: Vec<Option<Ulid>> = item_type
        .properties()
        .pluck(ItemTypeProperty::shared_property_id)
        .await?;
    let (own, shared): (Vec<_>, Vec<_>) = shared
        .into_iter()
        .partition(|shared| is_alone(shared.linked_item_types.as_ref()) && used.contains(&Some(shared.id)));
    if let Some(shared) = shared.iter().find(|shared| is_alone(shared.linked_item_types.as_ref())) {
        invalid!("item_type" => naming("errors.item_type_in_shared_property", [shared.label.as_str()]));
    }

    let names_it = |types: &LinkedItemTypes| types.named().contains(&id);
    for mut property in shared {
        if let Some(types) = property.linked_item_types.clone().filter(names_it) {
            update!(property {
                linked_item_types: types.without(id)
            })
            .await?;
        }
    }
    for mut property in properties {
        if let Some(types) = property.linked_item_types.clone().filter(names_it) {
            let is_shared = property.shared_property_id.is_some();
            let write = async {
                update!(property {
                    linked_item_types: types.without(id)
                })
                .await
            };
            if is_shared {
                without_logging(write).await?;
            } else {
                write.await?;
            }
        }
    }

    Ok(own)
}

/// Read the type again and keep its other changes, and the saves of its items, waiting until the end of the
/// transaction.
async fn lock(item_type: &mut ItemType) -> laravel::Result<()> {
    *item_type = ItemType::query().lock_for_update().find_or_fail(item_type.id).await?;

    Ok(())
}

/// Put the types in the order of `ids`; types left out keep their position. The activity log gets one line, since
/// the positions are written without model events.
pub async fn reorder(ids: &[Ulid]) -> laravel::Result<()> {
    db::transaction(async |_| {
        // Before writing them in another order.
        ItemType::lock_all().await?;
        ItemType::reorder(ids).await?;
        Entry::new(LogName::ItemTypes, "reordered").record().await
    })
    .await
}

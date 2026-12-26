//! The properties that several item types share, each change saved in one transaction. What is common to these types is
//! copied to the property of each, whose id never changes: no header, layout nor value is rewritten.

use std::collections::HashSet;
use std::slice;

use laravel::db;
use laravel::model::{create, update};
use laravel::str::Ulid;
use laravel::validation::invalid;
use serde_json::{Map, json};
use spatie_activitylog::without_logging;

use crate::actions::activity_log::{self, Entry};
use crate::actions::item_types::linked_types;
use crate::models::{
    ItemLink, ItemType, ItemTypeProperty, LogName, PropertyFields, PropertyUsesOfType, RefusedChange, SharedProperty,
    Titles, TypeProperty, changes_format,
};
use crate::support::messages::naming;

/// A new shared property, that no type uses yet.
pub async fn create(mut fields: PropertyFields) -> laravel::Result<SharedProperty> {
    db::transaction(async move |_| {
        ItemType::hold(&linked_types(slice::from_ref(&fields))).await?;
        fields.check_shared().await?;

        create!(SharedProperty { ..&fields }).await
    })
    .await
}

/// Change what is common to every type that uses it. The values of the items of any of them may refuse it, as they
/// refuse a change of a type's own property (see [`ItemType::save_properties`]), and so may a slug that one of them has
/// already: the message names the types. A change that deletes the values associated with entities in more than
/// `delete_values` items is refused, with their number as the error on `link_values`, so that the page asks before
/// sending it again.
pub async fn update(
    shared: &mut SharedProperty,
    mut fields: PropertyFields,
    delete_values: u64,
) -> laravel::Result<()> {
    db::transaction(async move |_| {
        let item_types = lock(shared, linked_types(slice::from_ref(&fields))).await?;
        fields.check_shared().await?;
        fields.shared_property_id = Some(shared.id);
        let mut properties = shared.properties().order_by(ItemTypeProperty::id).get().await?;
        check_slug(shared, &item_types, &fields.slug).await?;
        check_items(&item_types, &properties, &fields).await?;

        let mut losing = Vec::new();
        for property in &mut properties {
            if property.loses_values(fields.link_value.as_ref()) {
                property.load_lost_values().await?;
                losing.push(&*property);
            }
        }
        let items: u64 = losing.iter().map(|property| property.lost_values()).sum();
        if items > delete_values {
            invalid!("link_values" => items.to_string());
        }
        for property in losing {
            ItemTypeProperty::records()
                .delete_link_values(property.item_type_id, property.id)
                .await?;
        }

        let new_format = changes_format(shared.rules.as_ref(), fields.rules.as_ref());
        let old = shared.clone();
        without_logging(async { update!(shared { ..&fields }).await }).await?;
        let mut logged = Map::new();
        if items > 0 {
            logged.insert("values_deleted".into(), items.into());
        }
        activity_log::record_event(shared, "updated", Some(&old), logged).await?;

        for mut property in properties {
            let (required, position) = (property.required && !fields.two_way, property.position);
            without_logging(property.save_fields(&fields, required, position)).await?;
        }
        let mut retitled = HashSet::new();
        for mut item_type in item_types {
            if item_type.forget_properties_gone().await? || new_format {
                retitled.insert(item_type.id);
            }
        }

        Titles::hold().await?.refresh_types(&retitled).await
    })
    .await
}

/// Delete it, unless a type uses it.
pub async fn delete(mut shared: SharedProperty) -> laravel::Result<()> {
    db::transaction(async move |_| {
        let item_types = lock(&mut shared, Vec::new()).await?;
        if !item_types.is_empty() {
            invalid!("shared_property" => naming("errors.shared_property_used", names(&item_types, |_| true)));
        }

        shared.delete().await
    })
    .await
}

/// Leave each type that uses it with a property of its own, which has the copy already, and delete the shared one. The
/// links of a two-way property are common to its types: it's refused while there are some, and it becomes one-way.
pub async fn stop_sharing(mut shared: SharedProperty) -> laravel::Result<()> {
    db::transaction(async move |_| {
        let item_types = lock(&mut shared, Vec::new()).await?;
        if ItemLink::query()
            .filter(ItemLink::shared_property_id.eq(shared.id))
            .exists()
            .await?
        {
            invalid!("shared_property" => "errors.shared_property_two_way");
        }
        for mut property in shared.properties().get().await? {
            without_logging(async {
                update!(property {
                    shared_property_id: None::<Ulid>,
                    two_way: false,
                    other_label: None::<String>,
                })
                .await
            })
            .await?;
        }

        Entry::new(LogName::ItemTypes, "unshared")
            .about(&shared)
            .with(json!({ "name": shared.label, "item_types": names(&item_types, |_| true) }))
            .record()
            .await?;
        without_logging(shared.delete()).await
    })
    .await
}

/// Read the shared property again and keep its other changes waiting until the end of the transaction, then the types
/// that use it and those that it is about to link to, `linked`, with the saves of their items. No type starts using it
/// in the meantime: see [`SharedProperty::hold`].
async fn lock(shared: &mut SharedProperty, linked: Vec<Ulid>) -> laravel::Result<Vec<ItemType>> {
    *shared = SharedProperty::lock(shared.id).await?;
    let using =
        async || -> laravel::Result<Vec<Ulid>> { shared.properties().pluck(ItemTypeProperty::item_type_id).await };
    let mut item_types = ItemType::hold(&[using().await?, linked].concat()).await?;
    // A type may have stopped using it before its lock was free.
    let still_using = using().await?;
    item_types.retain(|item_type| still_using.contains(&item_type.id));

    Ok(item_types)
}

/// The names of the types that `are_named`, in the administrator's order.
fn names(item_types: &[ItemType], are_named: impl Fn(&ItemType) -> bool) -> Vec<&str> {
    let mut named: Vec<&ItemType> = item_types.iter().filter(|item_type| are_named(item_type)).collect();
    named.sort_by_key(|item_type| (item_type.position, item_type.id));

    named.into_iter().map(|item_type| item_type.plural.as_str()).collect()
}

/// Refuse a slug that another property of one of the types has.
async fn check_slug(shared: &SharedProperty, item_types: &[ItemType], slug: &str) -> laravel::Result<()> {
    let ids: Vec<Ulid> = item_types.iter().map(|item_type| item_type.id).collect();
    let taken: Vec<Ulid> = ItemTypeProperty::query()
        .filter(ItemTypeProperty::item_type_id.is_in(&ids))
        .filter(ItemTypeProperty::slug.eq(slug))
        .filter(ItemTypeProperty::shared_property_id.is_null() | ItemTypeProperty::shared_property_id.ne(shared.id))
        .pluck(ItemTypeProperty::item_type_id)
        .await?;
    if !taken.is_empty() {
        let names = names(item_types, |item_type| taken.contains(&item_type.id));
        invalid!("property.slug" => naming("errors.slug_taken_in", names));
    }

    Ok(())
}

/// Refuse what the items or the header of one of the types prevent, on the field that would change, with the names of
/// every type that prevents it.
async fn check_items(
    item_types: &[ItemType],
    properties: &[ItemTypeProperty],
    fields: &PropertyFields,
) -> laravel::Result<()> {
    let mut refused: Vec<((&str, &str), Ulid)> = Vec::new();
    for property in properties {
        let id = property.item_type_id;
        let uses = PropertyUsesOfType::of(ItemTypeProperty::records(), id).await?;
        if let Some(change) = property.refused_change(fields, &uses.property(property.id)) {
            let message = match change {
                RefusedChange::Kind | RefusedChange::EntityType => "errors.shared_property_in_use",
                RefusedChange::TwoWay | RefusedChange::OtherLabel => "errors.shared_property_linked",
                RefusedChange::LinkedItemTypes => "errors.shared_property_links_to_type",
                RefusedChange::SingleValue => "errors.shared_property_has_several",
                RefusedChange::Precision | RefusedChange::LinkPrecision => "errors.shared_property_precision",
            };
            refused.push(((change.field(), message), id));
        }

        let is_whole_title =
            |item_type: &ItemType| item_type.id == id && item_type.header.is_titled_only_by(property.id);
        if !fields.kind.fits_header() && item_types.iter().any(is_whole_title) {
            refused.push((("kind", "errors.shared_property_is_title"), id));
        }
    }

    if let Some((refusal, _)) = refused.first().copied() {
        let names = names(item_types, |item_type| refused.contains(&(refusal, item_type.id)));
        invalid!(format!("property.{}", refusal.0) => naming(refusal.1, names));
    }

    Ok(())
}

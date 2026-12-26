//! The links of an item to other items of its user, as its form sends them. Those of a two-way property show on both
//! items: a save, or a deletion, changes the others too, and their histories say so.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::validation::InvalidInput;
use serde_json::{Map, Value, json};

use crate::actions::values;
use crate::models::{
    Item, ItemLink, ItemLinks, ItemType, ItemTypeProperty, LinkField, LinkedItem, PropertyKind, SentValues,
    TypeProperty, entity_id,
};

/// Keep every item type as it is, before the entity types and the items: a link reaches items of any type. Whoever
/// changes a type writes its items in any order.
pub async fn hold_types() -> laravel::Result<()> {
    ItemType::query().order_by(ItemType::id).shared_lock().get().await?;

    Ok(())
}

/// Keep the other changes of the links of a user's items waiting until the end of the transaction, before the lock on
/// any item: which ones a save changes then stays the same while it locks them.
async fn hold_user(user: u64) -> laravel::Result<()> {
    // Not the row of the user, which an assistant's review locks before the types.
    let key = format!("item links of user {user}");
    db::query!("SELECT pg_advisory_xact_lock(hashtextextended({key}, 0))::text")
        .select()
        .await?;

    Ok(())
}

/// The items `ids` of the user, locked in the order of their ids; someone else's are as good as none.
async fn lock(user: u64, ids: BTreeSet<Ulid>) -> laravel::Result<HashMap<Ulid, Item>> {
    let items = Item::query()
        .filter(Item::user_id.eq(user))
        .filter(Item::id.is_in(ids))
        .order_by(Item::id)
        .lock_for_update()
        .get()
        .await?;

    Ok(items.into_iter().map(|item| (item.id, item)).collect())
}

/// The items `ids` of the user, locked together with those they're linked to, for a transaction that then saves them one
/// after the other: the save of each would otherwise lock the items it's linked to in any order. The caller holds the
/// item types, then the entity types.
pub async fn hold_items(user: u64, ids: &BTreeSet<Ulid>) -> laravel::Result<HashMap<Ulid, Item>> {
    hold_user(user).await?;
    let named: Vec<Ulid> = ids.iter().copied().collect();
    let links = ItemLink::of(&named).await?;
    let mut items = lock(user, ids_in(links.values()).into_iter().chain(named).collect()).await?;
    items.retain(|id, _| ids.contains(id));

    Ok(items)
}

/// Other items that a save or a deletion may change, with the links that they had.
#[derive(Default)]
struct Others {
    items: HashMap<Ulid, Item>,
    before: HashMap<Ulid, ItemLinks>,
    /// Every item that they were linked to, even one that is then deleted.
    names: HashMap<Ulid, LinkedItem>,
}

impl Others {
    async fn of(items: HashMap<Ulid, Item>) -> laravel::Result<Self> {
        let ids: Vec<Ulid> = items.keys().copied().collect();
        let before = ItemLink::of(&ids).await?;

        Ok(Self {
            names: LinkedItem::named(&ids_in(before.values())).await?,
            items,
            before,
        })
    }

    /// Record the change of each whose links aren't the same anymore. It isn't an edit of it: its `updated_at` stays.
    async fn record_changes(self) -> laravel::Result<()> {
        let ids: Vec<Ulid> = self.items.keys().copied().collect();
        let mut after = ItemLink::of(&ids).await?;
        let mut changed: Vec<(Item, ItemLinks, ItemLinks)> = Vec::new();
        for (id, item) in self.items {
            let before = self.before.get(&id).cloned().unwrap_or_default();
            let after = after.remove(&id).unwrap_or_default();
            if before != after {
                changed.push((item, before, after));
            }
        }
        changed.sort_by_key(|(item, ..)| item.id);

        for (mut item, before, after) in changed {
            item.load(Item::item_type.with(ItemType::properties_in_order())).await?;
            let logged = logged(&before, &after, &self.names).await?;
            let old = item.clone();
            // An update of no column has no entry: only what is recorded has this date, never the item.
            item.updated_at = laravel::now().into();
            values::record(
                &item,
                "updated",
                Some(&old),
                &item.item_type.properties,
                |written| &mut written.values,
                item.title.as_deref(),
                logged,
            )
            .await?;
        }

        Ok(())
    }
}

fn ids_in<'a>(links: impl IntoIterator<Item = &'a ItemLinks>) -> Vec<Ulid> {
    links
        .into_iter()
        .flat_map(BTreeMap::values)
        .flatten()
        .copied()
        .collect()
}

/// What the activity log keeps of a change of links, as the properties of the entry: the fields that changed, with the
/// ids before and after, and the titles that go with these ids. `known` has those of the items that may be gone.
async fn logged(
    before: &ItemLinks,
    after: &ItemLinks,
    known: &HashMap<Ulid, LinkedItem>,
) -> laravel::Result<Map<String, Value>> {
    let fields: BTreeSet<LinkField> = before.keys().chain(after.keys()).copied().collect();
    let mut changes = Map::new();
    let mut ids = Vec::new();
    for field in fields {
        let (old, new) = (before.get(&field), after.get(&field));
        if old != new {
            ids.extend(old.into_iter().chain(new).flatten().copied());
            changes.insert(field.to_string(), json!({ "old": old, "new": new }));
        }
    }
    if changes.is_empty() {
        return Ok(Map::new());
    }

    let mut names = LinkedItem::named(&ids).await?;
    for id in ids {
        if let Some(name) = known.get(&id) {
            names.entry(id).or_insert_with(|| name.clone());
        }
    }

    Ok(Map::from_iter([
        ("links".to_owned(), changes.into()),
        ("items".to_owned(), serde_json::to_value(names)?),
    ]))
}

/// The links that a form gives an item, and those of the items on their other side. All of them are locked.
#[derive(Default)]
pub struct Linking {
    /// The fields of its type, with their ids as the form sends them, or `None` for what isn't one.
    sent: Vec<(LinkField, Vec<Option<Ulid>>)>,
    /// The fields whose value isn't a list.
    malformed: Vec<LinkField>,
    before: ItemLinks,
    /// Those of the item it's a copy of, which it can have too.
    original: ItemLinks,
    others: Others,
    /// The items that it copies the images of.
    copied: HashMap<Ulid, Item>,
}

impl Linking {
    /// Take the links out of the `values` that a form sends, for the `item` it edits or for a new one, and lock every
    /// item of the user that saving them reaches, `item` included, with those it's a copy of, `copied`. A field that
    /// the form doesn't have keeps its links: another item may have made them since the form opened, before the type
    /// had it. The caller holds the item types, then the entity types.
    pub async fn hold(
        user: u64,
        properties: &[ItemTypeProperty],
        values: &mut SentValues,
        item: Option<Ulid>,
        copied: BTreeSet<Ulid>,
    ) -> laravel::Result<Self> {
        let mut linking = Self::default();
        let mut untouched = Vec::new();
        for field in properties.iter().flat_map(LinkField::of) {
            match values.fields.remove(&field.to_string()) {
                None => untouched.push(field),
                Some(Value::Null) => {}
                Some(Value::Array(rows)) => linking.sent.push((field, rows.iter().map(entity_id).collect())),
                Some(_) => linking.malformed.push(field),
            }
        }

        hold_user(user).await?;
        linking.before = links_of(item).await?;
        for field in untouched {
            if let Some(ids) = linking.before.get(&field) {
                linking.sent.push((field, ids.iter().copied().map(Some).collect()));
            }
        }
        let sent = linking.sent.iter().flat_map(|(_, rows)| rows).copied().flatten();
        let linked: BTreeSet<Ulid> = sent.chain(ids_in([&linking.before])).collect();
        let mut items = lock(user, linked.iter().chain(&copied).copied().chain(item).collect()).await?;
        if let Some(original) = values.copied_from
            && items.contains_key(&original)
        {
            linking.original = links_of(Some(original)).await?;
        }

        linking.copied = items
            .iter()
            .filter(|(id, _)| copied.contains(id))
            .map(|(id, item)| (*id, item.clone()))
            .collect();
        items.retain(|id, _| linked.contains(id) && Some(*id) != item);
        linking.others = Others::of(items).await?;

        Ok(linking)
    }

    /// An item of the user that this one copies something of, unless it's gone or someone else's.
    pub fn copied(&self, id: Option<Ulid>) -> Option<&Item> {
        self.copied.get(&id?)
    }

    /// Why the form is refused, by field. An item that is gone, someone else's, of a type that the property doesn't
    /// link to, or the item itself, has the same error, so that nobody learns that another user's exists. One that is
    /// linked already stays allowed, whatever its type: the other side of a two-way link can be of any.
    pub fn errors(&self, properties: &[ItemTypeProperty]) -> InvalidInput {
        let mut errors = InvalidInput::new();
        for field in &self.malformed {
            errors.add(format!("values.{field}"), "errors.invalid");
        }
        for property in properties.iter().filter(|property| property.kind == PropertyKind::Item) {
            let is_empty = |field: LinkField| {
                let rows = self.sent.iter().find(|(sent, _)| *sent == field);
                rows.is_none_or(|(_, rows)| rows.is_empty()) && !self.malformed.contains(&field)
            };
            if property.required && LinkField::of(property).all(is_empty) {
                errors.add(format!("values.{}", property.id), "errors.required");
            }
        }

        for (field, rows) in &self.sent {
            let Some(property) = properties.iter().find(|property| property.id == field.property) else {
                continue;
            };
            if !property.multiple && rows.len() > 1 {
                errors.add(format!("values.{field}"), "errors.invalid");
                continue;
            }
            let mut linked = HashSet::new();
            for (position, id) in rows.iter().enumerate() {
                if !id.is_some_and(|id| linked.insert(id) && self.can_link(property, *field, id)) {
                    // As for entities, the only one of a single value has its error under the field.
                    let row = if property.multiple {
                        format!(".{position}")
                    } else {
                        String::new()
                    };
                    errors.add(format!("values.{field}{row}"), "errors.invalid");
                }
            }
        }

        errors
    }

    fn can_link(&self, property: &ItemTypeProperty, field: LinkField, id: Ulid) -> bool {
        let is_linked = |links: &ItemLinks| links.get(&field).is_some_and(|ids| ids.contains(&id));

        self.others.items.get(&id).is_some_and(|item| {
            is_linked(&self.before)
                || is_linked(&self.original)
                || property
                    .linked_item_types()
                    .is_some_and(|types| types.has(item.item_type_id))
        })
    }

    fn wanted(&self) -> ItemLinks {
        self.sent
            .iter()
            .filter(|(_, rows)| !rows.is_empty())
            .map(|(field, rows)| (*field, rows.iter().copied().flatten().collect()))
            .collect()
    }

    pub fn changes_links(&self) -> bool {
        self.wanted() != self.before
    }

    /// Write the links of `item`, once everything is checked, and record the change of the others that show a two-way
    /// one. Returns what the entry of the item keeps of it.
    pub async fn apply(self, item: &Item, properties: &[ItemTypeProperty]) -> laravel::Result<Map<String, Value>> {
        let after = self.wanted();
        if after == self.before {
            return Ok(Map::new());
        }

        let mut rows = ItemLink::query()
            .filter(ItemLink::item_id.eq(item.id) | ItemLink::linked_item_id.eq(item.id))
            .get()
            .await?;
        for (property, field) in properties
            .iter()
            .flat_map(|property| LinkField::of(property).map(move |field| (property, field)))
        {
            let side = Side { property, field, item };
            let wanted = after.get(&field).map_or(&[][..], Vec::as_slice);
            for row in rows.extract_if(.., |row| side.other(row).is_some_and(|other| !wanted.contains(&other))) {
                row.delete().await?;
            }
            for (position, other) in (0..).zip(wanted) {
                match rows.iter_mut().find(|row| side.other(row) == Some(*other)) {
                    Some(row) => side.place(row, position).await?,
                    None => side.add(*other, position).await?,
                }
            }
        }
        let logged = logged(&self.before, &after, &self.others.names).await?;
        // On the heap, as every step of a save adds to the stack.
        Box::pin(self.others.record_changes()).await?;

        Ok(logged)
    }
}

async fn links_of(item: Option<Ulid>) -> laravel::Result<ItemLinks> {
    let Some(item) = item else {
        return Ok(ItemLinks::new());
    };

    Ok(ItemLink::of(&[item]).await?.remove(&item).unwrap_or_default())
}

/// A field of an item, as the rows of its links have it.
struct Side<'a> {
    property: &'a ItemTypeProperty,
    field: LinkField,
    item: &'a Item,
}

impl Side<'_> {
    /// The property that the rows name: itself, or the shared one when it's two-way.
    fn keys(&self) -> (Option<Ulid>, Option<Ulid>) {
        if self.property.two_way {
            (None, self.property.shared_property_id)
        } else {
            (Some(self.property.id), None)
        }
    }

    /// The item at the other end of `row`, when this field shows it. With the same label on both sides, a link shows in
    /// it whichever item made it.
    fn other(&self, row: &ItemLink) -> Option<Ulid> {
        if (row.item_type_property_id, row.shared_property_id) != self.keys() {
            return None;
        }
        let is_single = self.property.two_way && self.property.other_label.is_none();
        if row.item_id == self.item.id && !self.field.is_other {
            Some(row.linked_item_id)
        } else if row.linked_item_id == self.item.id && (self.field.is_other || is_single) {
            Some(row.item_id)
        } else {
            None
        }
    }

    async fn place(&self, row: &mut ItemLink, position: i32) -> laravel::Result<()> {
        if row.item_id == self.item.id {
            update!(row { position }).await
        } else {
            update!(row {
                linked_position: position
            })
            .await
        }
    }

    /// Link to `other`, which gets the item at the end of its list.
    async fn add(&self, other: Ulid, position: i32) -> laravel::Result<()> {
        let (item_type_property_id, shared_property_id) = self.keys();
        // Among those that nobody has ordered, the oldest link comes first.
        let last = i32::MAX;
        let (item_id, linked_item_id, position, linked_position) = if self.field.is_other {
            (other, self.item.id, last, position)
        } else {
            (self.item.id, other, position, last)
        };
        create!(ItemLink {
            item_type_property_id,
            shared_property_id,
            item_id,
            linked_item_id,
            position,
            linked_position,
        })
        .await?;

        Ok(())
    }
}

/// Items about to be deleted, with those that lose a link with them. All of them are locked.
pub struct Unlinking {
    pub items: Vec<Item>,
    others: Others,
}

impl Unlinking {
    /// Those of `ids` that are the user's, each with its type and its properties. The caller holds the item types, then
    /// the entity types.
    pub async fn hold(user: u64, ids: &BTreeSet<Ulid>) -> laravel::Result<Self> {
        hold_user(user).await?;
        let deleted: Vec<Ulid> = ids.iter().copied().collect();
        let showing = ItemLink::showing(&deleted).await?;
        let mut locked = lock(user, showing.into_values().flatten().chain(deleted).collect()).await?;
        let mut items: Vec<Item> = ids.iter().filter_map(|id| locked.remove(id)).collect();
        items
            .load(Item::item_type.with(ItemType::properties_in_order()))
            .await?;

        Ok(Self {
            items,
            others: Others::of(locked).await?,
        })
    }

    /// Record what the others lost, once the items are deleted and their links with them.
    pub async fn record_losses(self) -> laravel::Result<()> {
        self.others.record_changes().await
    }
}

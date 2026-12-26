//! The links between the items of a user, through a property of the `item` kind. They are rows rather than ids in the
//! values: when the property is two-way, both items read the same one, so they can't disagree.

use std::collections::{BTreeMap, HashMap};
use std::fmt;

use laravel::db::{self, AssertSqlSafe};
use laravel::model::model;
use laravel::str::Ulid;
use serde::ser::Error;
use serde::{Deserialize, Serialize, Serializer};
use serde_json::{Map, Value, json};

use crate::models::{Item, ItemTypeProperty, PropertyKind, values};

/// The item types that a property can link to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, db::Json)]
#[serde(untagged)]
pub enum LinkedItemTypes {
    /// `"all"`: every one, those added later included.
    Every(EveryType),
    Only(Vec<Ulid>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EveryType {
    #[serde(rename = "all")]
    All,
}

impl LinkedItemTypes {
    pub const ALL: Self = Self::Every(EveryType::All);

    pub fn has(&self, item_type: Ulid) -> bool {
        match self {
            Self::Every(_) => true,
            Self::Only(ids) => ids.contains(&item_type),
        }
    }

    /// Those it names one by one.
    pub fn named(&self) -> &[Ulid] {
        match self {
            Self::Every(_) => &[],
            Self::Only(ids) => ids,
        }
    }

    /// The same without a type about to be deleted, or `None` when it names no other.
    pub fn without(&self, item_type: Ulid) -> Option<Self> {
        match self {
            Self::Every(_) => Some(self.clone()),
            Self::Only(ids) => {
                let ids: Vec<Ulid> = ids.iter().copied().filter(|id| *id != item_type).collect();
                (!ids.is_empty()).then_some(Self::Only(ids))
            }
        }
    }
}

/// A link: `item_id` is the one that has the label of the property, and `linked_item_id` the one that has the other
/// label, if any.
#[model]
pub struct ItemLink {
    pub id: Ulid,
    /// The property, unless it's two-way.
    pub item_type_property_id: Option<Ulid>,
    /// The two-way property. The type of either item may not use it: the link then shows on the other one only.
    pub shared_property_id: Option<Ulid>,
    pub item_id: Ulid,
    pub linked_item_id: Ulid,
    /// Its place in the list of `item_id`.
    pub position: i32,
    /// Its place in the list of `linked_item_id`, for a two-way property.
    pub linked_position: i32,
}

/// A field of the form of an item, and a line of its card: a property, or the other side of a two-way property with two
/// labels, written `<property id>.other`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LinkField {
    pub property: Ulid,
    pub is_other: bool,
}

impl fmt::Display for LinkField {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}{}",
            self.property,
            if self.is_other { ".other" } else { "" }
        )
    }
}

impl LinkField {
    /// Those of `property`, in their order; none when it doesn't link to items.
    pub fn of(property: &ItemTypeProperty) -> impl Iterator<Item = Self> + use<> {
        let field = |is_other| Self {
            property: property.id,
            is_other,
        };
        let links = property.kind == PropertyKind::Item;

        [
            links.then(|| field(false)),
            (links && property.other_label.is_some()).then(|| field(true)),
        ]
        .into_iter()
        .flatten()
    }
}

/// The items that an item links to, in their order, by field; only the fields with a link are there.
pub type ItemLinks = BTreeMap<LinkField, Vec<Ulid>>;

/// Each link as an item shows it: once for a one-way link, on the item that has it, and on both for a two-way one, when
/// the type of the item uses the property.
const SIDES: &str = "
    SELECT properties.id AS property, FALSE AS is_other, links.item_id AS item, links.linked_item_id AS linked,
           links.position, links.id AS link
    FROM item_links AS links
    JOIN item_type_properties AS properties ON properties.id = links.item_type_property_id
    UNION ALL
    SELECT properties.id, FALSE, links.item_id, links.linked_item_id, links.position, links.id
    FROM item_links AS links
    JOIN items ON items.id = links.item_id
    JOIN item_type_properties AS properties
        ON properties.shared_property_id = links.shared_property_id AND properties.item_type_id = items.item_type_id
    UNION ALL
    SELECT properties.id, properties.other_label IS NOT NULL, links.linked_item_id, links.item_id,
           links.linked_position, links.id
    FROM item_links AS links
    JOIN items ON items.id = links.linked_item_id
    JOIN item_type_properties AS properties
        ON properties.shared_property_id = links.shared_property_id AND properties.item_type_id = items.item_type_id";

/// How many items, of every user, use the properties that link to items.
#[derive(Default)]
pub(super) struct LinkUses {
    /// Those with a link, by property id.
    pub items: HashMap<Ulid, u64>,
    /// Those with several.
    pub several: HashMap<Ulid, u64>,
}

impl ItemLink {
    /// The links of each of `items`, by item id; only those with a link are there.
    pub async fn of(items: &[Ulid]) -> laravel::Result<HashMap<Ulid, ItemLinks>> {
        let mut links: HashMap<Ulid, ItemLinks> = HashMap::new();
        for row in sides_where("item", items, "ORDER BY position, link").await? {
            let field = LinkField {
                property: row.try_get("property")?,
                is_other: row.try_get("is_other")?,
            };
            links
                .entry(row.try_get("item")?)
                .or_default()
                .entry(field)
                .or_default()
                .push(row.try_get("linked")?);
        }

        Ok(links)
    }

    /// The items that show a link to each of `items`, which they lose when it's deleted, by the id of the latter.
    pub async fn showing(items: &[Ulid]) -> laravel::Result<HashMap<Ulid, Vec<Ulid>>> {
        let mut showing: HashMap<Ulid, Vec<Ulid>> = HashMap::new();
        for row in sides_where("linked", items, "ORDER BY item").await? {
            let ids = showing.entry(row.try_get("linked")?).or_default();
            let item = row.try_get("item")?;
            if ids.last() != Some(&item) {
                ids.push(item);
            }
        }

        Ok(showing)
    }

    /// How many items use each property, of one type or of all.
    pub(super) async fn uses(of_type: Option<Ulid>) -> laravel::Result<LinkUses> {
        let of_type = of_type.map_or("TRUE".to_owned(), |id| format!("properties.item_type_id = '{id}'"));
        let rows = select(format!(
            "SELECT property AS key, COUNT(*) AS items, COUNT(*) FILTER (WHERE links > 1) AS several
             FROM (
                 SELECT sides.property, COUNT(*) AS links
                 FROM ({SIDES}) AS sides
                 JOIN item_type_properties AS properties ON properties.id = sides.property
                 WHERE {of_type}
                 GROUP BY sides.property, sides.item
             ) AS items
             GROUP BY property"
        ))
        .await?;

        let mut uses = LinkUses::default();
        for row in rows {
            let property: Ulid = row.try_get("key")?;
            for (counts, column) in [(&mut uses.items, "items"), (&mut uses.several, "several")] {
                let count: i64 = row.try_get(column)?;
                if count > 0 {
                    counts.insert(property, count.unsigned_abs());
                }
            }
        }

        Ok(uses)
    }

    /// How many items of each type, of every user, are linked to through each property, by property id then by type id:
    /// the property can't stop linking to these types.
    pub async fn linked_types() -> laravel::Result<HashMap<Ulid, HashMap<Ulid, u64>>> {
        let rows = select(format!(
            "SELECT sides.property, items.item_type_id AS type, COUNT(DISTINCT items.id) AS count
             FROM ({SIDES}) AS sides
             JOIN items ON items.id = sides.linked
             GROUP BY sides.property, items.item_type_id"
        ))
        .await?;

        let mut types: HashMap<Ulid, HashMap<Ulid, u64>> = HashMap::new();
        for row in rows {
            let count: i64 = row.try_get("count")?;
            types
                .entry(row.try_get("property")?)
                .or_default()
                .insert(row.try_get("type")?, count.unsigned_abs());
        }

        Ok(types)
    }

    /// How many items of the other types, of every user, lose a link when each type is deleted with its items, by type
    /// id; only the types with such items are there.
    pub async fn losing_with_types() -> laravel::Result<HashMap<Ulid, u64>> {
        let rows = select(format!(
            "SELECT linked.item_type_id AS key, COUNT(DISTINCT items.id) AS count
             FROM ({SIDES}) AS sides
             JOIN items AS linked ON linked.id = sides.linked
             JOIN items ON items.id = sides.item
             WHERE items.item_type_id <> linked.item_type_id
             GROUP BY linked.item_type_id"
        ))
        .await?;

        values::counts(rows)
    }
}

/// The sides whose `column` is one of `ids`.
async fn sides_where(column: &'static str, ids: &[Ulid], order: &'static str) -> laravel::Result<Vec<db::Row>> {
    // Ids only, so nothing a user wrote.
    let ids: Vec<String> = ids.iter().map(|id| format!("'{id}'")).collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }

    select(format!(
        "SELECT * FROM ({SIDES}) AS sides WHERE {column} IN ({}) {order}",
        ids.join(", ")
    ))
    .await
}

async fn select(sql: String) -> laravel::Result<Vec<db::Row>> {
    db::default_connection()?.query(AssertSqlSafe(sql)).select().await
}

/// What a page shows of an item that another one links to: both are always the same user's.
#[derive(Clone, Debug, Serialize)]
pub struct LinkedItem {
    /// `None` when it's untitled.
    pub title: Option<String>,
    /// The name of its type.
    pub singular: String,
}

impl LinkedItem {
    /// Each of the items `ids`, by id.
    pub async fn named(ids: &[Ulid]) -> laravel::Result<HashMap<Ulid, Self>> {
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        let items = Item::query()
            .with(Item::item_type)
            .filter(Item::id.is_in(ids))
            .get()
            .await?;

        Ok(items.into_iter().map(|item| (item.id, Self::from(item))).collect())
    }
}

/// Its type is loaded.
impl From<Item> for LinkedItem {
    fn from(item: Item) -> Self {
        Self {
            singular: item.item_type.singular.clone(),
            title: item.title,
        }
    }
}

/// What a page needs of the links of the items it shows.
#[derive(Default)]
pub struct ShownLinks {
    links: HashMap<Ulid, ItemLinks>,
    showing: HashMap<Ulid, Vec<Ulid>>,
    /// The items that they link to, by id.
    pub items: HashMap<Ulid, LinkedItem>,
}

impl ShownLinks {
    pub async fn of(items: &[Item]) -> laravel::Result<Self> {
        let ids: Vec<Ulid> = items.iter().map(|item| item.id).collect();
        let links = ItemLink::of(&ids).await?;
        let linked: Vec<Ulid> = links.values().flat_map(BTreeMap::values).flatten().copied().collect();

        Ok(Self {
            items: LinkedItem::named(&linked).await?,
            showing: ItemLink::showing(&ids).await?,
            links,
        })
    }

    /// One of the items, as the page gets it.
    pub fn show(&self, item: Item) -> ShownItem {
        ShownItem {
            links: self.links.get(&item.id).cloned().unwrap_or_default(),
            linked_by: self.showing.get(&item.id).cloned().unwrap_or_default(),
            item,
        }
    }
}

/// An item with its links among its values, by field, and `linked_by`, the ids of the items that lose a link when it's
/// deleted.
pub struct ShownItem {
    item: Item,
    links: ItemLinks,
    linked_by: Vec<Ulid>,
}

impl Serialize for ShownItem {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut item = serde_json::to_value(&self.item).map_err(S::Error::custom)?;
        if let Some(values) = item["values"].as_object_mut() {
            values.extend(links_by_name(&self.links));
        }
        item["linked_by"] = json!(self.linked_by);

        item.serialize(serializer)
    }
}

fn links_by_name(links: &ItemLinks) -> Map<String, Value> {
    links
        .iter()
        .map(|(field, ids)| (field.to_string(), json!(ids)))
        .collect()
}

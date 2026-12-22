use std::collections::HashMap;

use laravel::auth::policy;
use laravel::db;
use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::pagination::Paginator;
use laravel::str::Ulid;
use laravel::stream::Stream;
use laravel::time::Timestamp;
use serde_json::{Map, Value, json};
use spatie_activitylog::{ActivityDraft, ActivityModel, LogOptions};

use crate::models::{Image, ItemType, ItemTypeProperty, Link, LinkValue, LogName, PropertyValues, User, values};

const PER_PAGE: u64 = 30;

/// The JSON path, from a property's links, of the values associated with their entities.
const LINK_VALUES: &str = "$[*].value";

/// One thing of a user's collection, like a book, with a value for some of its type's properties.
#[model]
pub struct Item {
    pub id: Ulid,
    #[serde(skip)]
    pub user_id: u64,
    pub item_type_id: Ulid,
    pub values: Json<PropertyValues>,
    #[serde(serialize_with = "Image::for_page")]
    pub image: Option<Image>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub item_type: BelongsTo<ItemType>,
}

impl Item {
    /// A page of the user's items, newest first; only those of `item_type` when it is given.
    pub async fn of(user: &User, item_type: Option<Ulid>) -> laravel::Result<Paginator<Self>> {
        Self::query()
            .filter(Self::user_id.eq(user.id))
            .when_some(item_type, |items, item_type| {
                items.filter(Self::item_type_id.eq(item_type))
            })
            .order_by(Self::created_at.desc())
            .order_by(Self::id.desc())
            .paginate(PER_PAGE)
            .await
    }

    /// How many items the user has of each type, by item type id; only types with such items are there.
    pub async fn counts_by_type(user: &User) -> laravel::Result<HashMap<Ulid, u64>> {
        let rows = db::query!(
            r#"SELECT item_type_id AS key, COUNT(*) AS count
               FROM items
               WHERE user_id = {user.id}
               GROUP BY item_type_id"#
        )
        .select()
        .await?;

        values::counts(rows)
    }

    /// The images of the items of a type, every user's.
    pub async fn images_of(item_type: Ulid) -> laravel::Result<Vec<Image>> {
        let images = Self::query()
            .filter(Self::item_type_id.eq(item_type))
            .filter(Self::image.is_not_null())
            .pluck(Self::image)
            .await?;

        Ok(images.into_iter().flatten().collect())
    }

    /// The items with an image, every user's, with their type and their user; read a page at a time.
    pub fn with_image() -> impl Stream<Item = laravel::Result<Self>> + Send + Unpin {
        Self::query()
            .with(Self::item_type)
            .with(Self::user)
            .filter(Self::image.is_not_null())
            .lazy_by_id(100)
    }

    /// The ids of the entities the item names, through any of the `properties` of its type: those it links to, and
    /// those associated with them.
    pub fn entity_ids(&self, properties: &[ItemTypeProperty]) -> Vec<Ulid> {
        properties
            .iter()
            .filter_map(|property| Some(property.entities_in(self.values.get(&property.id)?)))
            .flatten()
            .collect()
    }

    /// The item's values with every link in the shape its property stores now, to compare them with new ones: those
    /// saved before the property associated a value are plain ids.
    pub fn values_as_stored_now(&self, properties: &[ItemTypeProperty]) -> PropertyValues {
        let mut values = self.values.0.clone();
        for property in properties.iter().filter(|property| property.link_value.is_some()) {
            if let Some(Value::Array(rows)) = values.get_mut(&property.id) {
                for row in rows {
                    if let Some(link) = Link::read(row) {
                        *row = link.stored(true);
                    }
                }
            }
        }

        values
    }

    /// How many items, of every user, name each of `entities`, by entity id: linked through a property, or associated
    /// with another entity as its value. Only entities with items are there.
    pub async fn counts_by_entity(entities: &[Ulid]) -> laravel::Result<HashMap<Ulid, u64>> {
        if entities.is_empty() {
            return Ok(HashMap::new());
        }

        let entities: Vec<String> = entities.iter().map(Ulid::to_string).collect();
        let rows = db::query!(
            r#"SELECT entities.id AS key, COUNT(DISTINCT items.id) AS count
               FROM entities
               CROSS JOIN item_type_properties AS properties
               CROSS JOIN LATERAL (VALUES
                   (properties.entity_type_id::text, to_jsonb(entities.id)),
                   (properties.entity_type_id::text, jsonb_build_object('entity', entities.id)),
                   (properties.link_value ->> 'entity_type_id', jsonb_build_object('value', entities.id))
               ) AS link (entity_type_id, shape)
               JOIN items ON items.item_type_id = properties.item_type_id
                   AND items."values" @> jsonb_build_object(properties.id, jsonb_build_array(link.shape))
               WHERE entities.id IN ({...entities}) AND link.entity_type_id = entities.entity_type_id
               GROUP BY entities.id"#
        )
        .select()
        .await?;

        values::counts(rows)
    }

    /// How many items, of every user, link to several entities through each property, by property id; only properties
    /// with such items are there. Of one type's properties when `item_type` is given.
    pub async fn counts_with_several(item_type: Option<Ulid>) -> laravel::Result<HashMap<Ulid, u64>> {
        let item_type = item_type.map(|id| id.to_string());
        let rows = db::query!(
            r#"SELECT key, COUNT(*) AS count
               FROM items CROSS JOIN LATERAL jsonb_each(items."values") AS entry (key, value)
               WHERE ({item_type}::text IS NULL OR items.item_type_id = {item_type})
                   AND CASE jsonb_typeof(value) WHEN 'array' THEN jsonb_array_length(value) > 1 ELSE FALSE END
               GROUP BY key"#
        )
        .select()
        .await?;

        values::counts(rows)
    }

    /// How many items, of every user, associate a value with an entity of each property, by property id; only
    /// properties with such items are there.
    pub async fn counts_with_link_values() -> laravel::Result<HashMap<Ulid, u64>> {
        let rows = db::query!(
            r#"SELECT key, COUNT(*) AS count
               FROM items CROSS JOIN LATERAL jsonb_each(items."values") AS entry (key, value)
               WHERE jsonb_path_exists(value, {LINK_VALUES}::jsonpath)
               GROUP BY key"#
        )
        .select()
        .await?;

        values::counts(rows)
    }

    /// Whether an item associates a value with an entity of `property`, as `counts_with_link_values` counts.
    pub fn has_link_values(property: Ulid) -> db::Raw {
        let property = property.to_string();

        db::raw!(r#"jsonb_path_exists(items."values" -> {property}::text, {LINK_VALUES}::jsonpath)"#)
    }

    /// Delete the values associated with the entities of `property`, in the items of every user: each entity stays,
    /// once, at the place of its first row. The activity log has their number, in the entry of the property, not an
    /// entry for each.
    pub async fn delete_link_values(property: &ItemTypeProperty) -> laravel::Result<()> {
        let (item_type, property) = (property.item_type_id.to_string(), property.id.to_string());
        db::query!(
            r#"UPDATE items
               SET "values" = jsonb_set("values", ARRAY[{property}]::text[], (
                   SELECT jsonb_agg(entity ORDER BY position)
                   FROM (
                       SELECT COALESCE(link -> 'entity', link) AS entity, MIN(position) AS position
                       FROM jsonb_array_elements("values" -> {property}::text)
                           WITH ORDINALITY AS links (link, position)
                       GROUP BY 1
                   ) AS entities
               ))
               WHERE item_type_id = {item_type} AND jsonb_typeof("values" -> {property}::text) = 'array'"#
        )
        .update()
        .await?;

        Ok(())
    }

    /// How many items, of every user, have a value for each property, by property id; only properties with values
    /// are there. Of one type's properties when `item_type` is given.
    pub async fn counts_by_property(item_type: Option<Ulid>) -> laravel::Result<HashMap<Ulid, u64>> {
        let item_type = item_type.map(|id| id.to_string());
        let rows = db::query!(
            r#"SELECT key, COUNT(*) AS count
               FROM items CROSS JOIN LATERAL jsonb_object_keys(items."values") AS key
               WHERE {item_type}::text IS NULL OR items.item_type_id = {item_type}
               GROUP BY key"#
        )
        .select()
        .await?;

        values::counts(rows)
    }
}

#[factory(Item)]
pub struct ItemFactory;

impl ItemFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Item> {
        create!(Item {
            user: User::factory(),
            item_type: ItemType::factory(),
            values: PropertyValues::new(),
        })
    }
}

impl ActivityModel for Item {
    fn get_activitylog_options(&self) -> LogOptions {
        // A change of the image alone changes no value: `actions::items` records it, and nothing when nothing changed.
        LogName::Items.options().log_only(["values"]).log_empty_changes()
    }

    // `actions::items` loads the type with its properties before every write, and adds the titles of the entities and
    // what happened to the image.
    fn before_activity_logged(&self, activity: &mut ActivityDraft, _event: &str) -> spatie_activitylog::Result<()> {
        let Some(item_type) = self.item_type.try_loaded() else {
            return Ok(());
        };

        let link_values: Map<String, Value> = item_type
            .properties
            .try_loaded()
            .into_iter()
            .flatten()
            .filter_map(|property| {
                let LinkValue { label, kind, .. } = property.link_value.as_ref()?;
                Some((property.id.to_string(), json!({ "label": label, "kind": kind })))
            })
            .collect();
        if !link_values.is_empty() {
            activity.properties.insert("link_values".into(), link_values.into());
        }

        values::log_type(
            activity,
            ("item_type_id", item_type.id),
            &item_type.singular,
            item_type.gender,
            item_type.properties.try_loaded(),
        )
    }
}

/// A user sees and changes only their own items.
pub struct ItemPolicy;

#[policy]
impl ItemPolicy {
    pub fn manage(user: &User, item: &Item) -> bool {
        item.user_id == user.id
    }
}

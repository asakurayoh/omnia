use std::collections::HashMap;

use laravel::auth::policy;
use laravel::db;
use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::pagination::Paginator;
use laravel::str::Ulid;
use laravel::stream::Stream;
use laravel::time::Timestamp;
use spatie_activitylog::{ActivityDraft, ActivityModel, LogOptions};

use crate::models::{Image, ItemType, LogName, PropertyValues, User, linked_ids, values};

const PER_PAGE: u64 = 30;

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
    /// A page of the user's items, newest first.
    pub async fn of(user: &User) -> laravel::Result<Paginator<Self>> {
        Self::query()
            .filter(Self::user_id.eq(user.id))
            .order_by(Self::created_at.desc())
            .order_by(Self::id.desc())
            .paginate(PER_PAGE)
            .await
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

    /// The ids of the entities the item links to, through any of its properties.
    pub fn entity_ids(&self) -> impl Iterator<Item = Ulid> {
        self.values.values().filter_map(linked_ids).flatten()
    }

    /// How many items, of every user, link to each of `entities`, by entity id; only entities with items are there.
    pub async fn counts_by_entity(entities: &[Ulid]) -> laravel::Result<HashMap<Ulid, u64>> {
        if entities.is_empty() {
            return Ok(HashMap::new());
        }

        let entities: Vec<String> = entities.iter().map(Ulid::to_string).collect();
        let rows = db::query!(
            r#"SELECT entities.id AS key, COUNT(DISTINCT items.id) AS count
               FROM entities
               JOIN item_type_properties AS properties ON properties.entity_type_id = entities.entity_type_id
               JOIN items ON items.item_type_id = properties.item_type_id
                   AND items."values" @> jsonb_build_object(properties.id, jsonb_build_array(entities.id))
               WHERE entities.id IN ({...entities})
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

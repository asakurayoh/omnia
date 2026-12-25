use std::collections::{BTreeSet, HashMap};

use laravel::auth::{Access, policy};
use laravel::db;
use laravel::db::{Builder, Json};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::pagination::Paginator;
use laravel::str::Ulid;
use laravel::stream::Stream;
use laravel::time::Timestamp;
use laravel::validation::{Field, RuleError, ValidationRule};
use serde::Serialize;
use spatie_activitylog::{ActivityDraft, ActivityModel, LogOptions};

use crate::models::entity::OPTIONS;
use crate::models::filters::titled;
use crate::models::gallery::values_for_page;
use crate::models::sort_order::PER_PAGE;
use crate::models::{
    DateFilters, Image, ItemLink, ItemType, ItemTypeProperty, LinkedItemTypes, LogName, Merge, PropertyFilters,
    PropertyUses, PropertyValues, SortOrder, User, gallery_images, gallery_of, records, values,
};

/// The most items that one action takes, like `mostSelected` in `resources/js/lib/item-selection.ts`.
const MOST_AT_ONCE: usize = 500;

/// One thing of a user's collection, like a book, with a value for some of its type's properties.
#[model]
pub struct Item {
    pub id: Ulid,
    #[serde(skip)]
    pub user_id: u64,
    pub item_type_id: Ulid,
    #[serde(serialize_with = "values_for_page")]
    pub values: Json<PropertyValues>,
    /// The title its type's header gives it (`Titles`); `None` when it's untitled. The page renders its own.
    #[serde(skip)]
    pub title: Option<String>,
    /// What the lists compare in the order of titles (`Titles`); `None` comes last.
    #[serde(skip)]
    pub sort_title: Option<String>,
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
    /// Its image, then those of its galleries.
    pub fn images(&self) -> impl Iterator<Item = Image> {
        self.image.iter().cloned().chain(gallery_images(&self.values))
    }

    /// A page of the user's items that match the `filters`, in this `order`; only those of `item_type`, and those that
    /// name `entity`, when they are given. The links to its other pages keep the filters, the entity and the order.
    pub async fn of(
        user: &User,
        item_type: Option<Ulid>,
        entity: Option<Ulid>,
        filters: &PropertyFilters,
        order: &SortOrder,
    ) -> laravel::Result<Paginator<Self>> {
        Ok(order
            .sort(Self::matching(user, item_type, entity, filters))
            .paginate(PER_PAGE)
            .await?
            .appends(filters.query())
            .appends([("entity", entity)])
            .appends(order.query()))
    }

    /// A page of the user's items that name `entity`, by title, for the page of that entity.
    pub async fn associated_with(user: &User, entity: Ulid) -> laravel::Result<Paginator<Self>> {
        let items = Self::matching(user, None, Some(entity), &PropertyFilters::default());

        SortOrder::title().sort(items).paginate(PER_PAGE).await
    }

    /// A page of the items of `Item::of`, the last ones added first, for an AI assistant, which can also ask for the
    /// `dates` of the items.
    pub async fn search(
        user: &User,
        item_type: Option<Ulid>,
        entity: Option<Ulid>,
        filters: &PropertyFilters,
        dates: &DateFilters,
        page: u64,
    ) -> laravel::Result<Paginator<Self>> {
        let items = Self::matching(user, item_type, entity, filters)
            .filter(dates.added.condition(Self::created_at))
            .filter(dates.edited.condition(Self::updated_at));

        SortOrder::newest().sort(items).paginate(PER_PAGE).page(page).await
    }

    /// The ids of the items of every page of `Item::of`, or `None` when an action can't take that many.
    pub async fn ids_of(
        user: &User,
        item_type: Option<Ulid>,
        entity: Option<Ulid>,
        filters: &PropertyFilters,
    ) -> laravel::Result<Option<Vec<Ulid>>> {
        let ids = Self::matching(user, item_type, entity, filters)
            .order_by(Self::id)
            .limit(MOST_AT_ONCE as u64 + 1)
            .pluck(Self::id)
            .await?;

        Ok((ids.len() <= MOST_AT_ONCE).then_some(ids))
    }

    fn matching(
        user: &User,
        item_type: Option<Ulid>,
        entity: Option<Ulid>,
        filters: &PropertyFilters,
    ) -> Builder<Self> {
        let items = Self::owned_by(user.id, item_type)
            .when_some(entity, |items, entity| items.filter(records::ITEMS.naming(entity)));

        filters
            .conditions()
            .fold(items, |items, condition| items.filter(condition))
    }

    /// Those of `ids` that are the user's: someone else's items are as good as none.
    pub fn owned_among(user: &User, ids: &BTreeSet<Ulid>) -> Builder<Self> {
        Self::owned_by(user.id, None)
            .filter(Self::id.is_in(ids))
            .order_by(Self::id)
    }

    /// The first of the user's items, of the `types` of a property that links to items, whose title has `search` in it,
    /// as `Entity::options` finds them. `except` are those left out.
    pub async fn options(
        user: &User,
        types: &LinkedItemTypes,
        search: &str,
        except: &[Ulid],
    ) -> laravel::Result<Vec<Self>> {
        let of_types = matches!(types, LinkedItemTypes::Only(_)).then(|| Self::item_type_id.is_in(types.named()));
        let options = Self::owned_by(user.id, None)
            .with(Self::item_type)
            .filter(of_types)
            .filter(titled(search))
            .filter(!Self::id.is_in(except));

        SortOrder::title().sort(options).limit(OPTIONS).get().await
    }

    /// The page of `Item::of` that holds the item, without any filter; only among those of its type with `of_type`.
    pub async fn page(&self, of_type: bool, order: &SortOrder) -> laravel::Result<u64> {
        let items = Self::owned_by(self.user_id, of_type.then_some(self.item_type_id));

        order.page_of(self.id, items).await
    }

    fn owned_by(user: u64, item_type: Option<Ulid>) -> Builder<Self> {
        Self::query()
            .filter(Self::user_id.eq(user))
            .when_some(item_type, |items, item_type| {
                items.filter(Self::item_type_id.eq(item_type))
            })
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

    /// The images of the items of a type, every user's, those of their galleries included.
    pub async fn images_of(item_type: Ulid) -> laravel::Result<Vec<Image>> {
        let images = Self::query()
            .filter(Self::item_type_id.eq(item_type))
            .filter(Self::image.is_not_null())
            .pluck(Self::image)
            .await?;

        let of_galleries = records::ITEMS.gallery_images(item_type, None).await?;

        Ok(images.into_iter().flatten().chain(of_galleries).collect())
    }

    /// The items with an image, or one in a gallery, every user's, with their type and their user; read a page at a
    /// time.
    pub fn with_images() -> impl Stream<Item = laravel::Result<Self>> + Send + Unpin {
        Self::query()
            .with(Self::item_type)
            .with(Self::user)
            .filter(Self::image.is_not_null() | records::ITEMS.has_gallery())
            .lazy_by_id(100)
    }

    /// How many items name each of `entities`, by entity id, as `of` lists them: those of `owner`, or of every user
    /// without one. Linked through a property, or associated with another entity as its value. Only entities with items
    /// are there.
    pub async fn counts_by_entity(entities: &[Ulid], owner: Option<&User>) -> laravel::Result<HashMap<Ulid, u64>> {
        let counts = records::ITEMS
            .counts_by_entity(entities, owner.map(|owner| owner.id))
            .await?;

        Ok(counts
            .into_iter()
            .map(|(entity, by_type)| (entity, by_type.into_values().sum()))
            .collect())
    }

    /// Make every link of the items, of every user, to the entity that `merge` deletes lead to the one it keeps. Returns
    /// how many changed.
    pub async fn merge_links(merge: Merge) -> laravel::Result<u64> {
        let properties = ItemTypeProperty::query().get().await?;

        records::ITEMS.merge(merge, &properties).await
    }

    /// How many items, of every user, use each property, of every type.
    pub async fn property_uses() -> laravel::Result<PropertyUses> {
        records::ITEMS.property_uses().await
    }
}

/// No more ids than one action takes.
pub struct AtOnce;

impl AtOnce {
    pub fn message() -> String {
        format!("errors.too_many_items?max={MOST_AT_ONCE}")
    }
}

impl ValidationRule for AtOnce {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_array()) {
            Some(ids) if ids.len() > MOST_AT_ONCE => Err(field.reject(Self::message())),
            _ => Ok(()),
        }
    }
}

/// What the page shows of an item that is selected, which can be on another of its pages.
#[derive(Debug, Serialize)]
pub struct SelectedItem {
    id: Ulid,
    item_type_id: Ulid,
    title: Option<String>,
    /// The entities it links to, by property.
    links: PropertyValues,
    /// The items that lose a link when it's deleted, by id.
    linked_by: Vec<Ulid>,
}

impl SelectedItem {
    pub async fn all(items: Vec<Item>) -> laravel::Result<Vec<Self>> {
        let ids: Vec<Ulid> = items.iter().map(|item| item.id).collect();
        let mut showing = ItemLink::showing(&ids).await?;

        Ok(items
            .into_iter()
            .map(|item| {
                let linked_by = showing.remove(&item.id).unwrap_or_default();
                Self::new(item, linked_by)
            })
            .collect())
    }

    fn new(item: Item, linked_by: Vec<Ulid>) -> Self {
        let mut links = item.values.0;
        // Only links and galleries are lists.
        links.retain(|_, value| value.is_array() && gallery_of(value).is_empty());

        Self {
            id: item.id,
            item_type_id: item.item_type_id,
            title: item.title,
            links,
            linked_by,
        }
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

    /// Someone else's item answers as if it didn't exist.
    pub fn view_history(user: &User, item: &Item) -> Access {
        if Self::manage(user, item) {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

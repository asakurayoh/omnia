use std::collections::{HashMap, HashSet};
use std::slice;

use laravel::auth::policy;
use laravel::db;
use laravel::db::{Condition, Json};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model, update};
use laravel::pagination::Paginator;
use laravel::str::Ulid;
use laravel::stream::Stream;
use laravel::time::Timestamp;
use spatie_activitylog::{ActivityDraft, ActivityModel, LogOptions};
use spatie_permission::HasRoles;

use crate::models::filters::{containing, indexed, narrowed};
use crate::models::gallery::values_for_page;
use crate::models::rules::searched_number;
use crate::models::sort_order::PER_PAGE;
use crate::models::{
    EntityType, EntityTypeProperty, Formats, Image, Item, ItemType, LinkedEntities, LinkedEntity, LogName, Merge,
    PropertyFilters, PropertyUses, PropertyValues, SortOrder, User, entity_ids, gallery_images, permissions, records,
    shown_values, values,
};

/// The most entities offered at once for a property.
const OPTIONS: u64 = 20;

/// One person, company or place that items refer to, like the author Frank Herbert, with a value for some of its type's
/// properties. Entities belong to nobody: every user sees the same ones.
#[model]
pub struct Entity {
    pub id: Ulid,
    pub entity_type_id: Ulid,
    #[serde(serialize_with = "values_for_page")]
    pub values: Json<PropertyValues>,
    /// The title its type's header gives it (`Titles`), which finds duplicates; `None` when it's untitled. The page
    /// renders its own.
    #[serde(skip)]
    pub title: Option<String>,
    /// What the lists compare in the order of titles (`Titles`); `None` comes last.
    #[serde(skip)]
    pub sort_title: Option<String>,
    /// Only when its type allows one.
    #[serde(serialize_with = "Image::for_page")]
    pub image: Option<Image>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub entity_type: BelongsTo<EntityType>,
}

impl Entity {
    /// Its image, then those of its galleries.
    pub fn images(&self) -> impl Iterator<Item = Image> {
        self.image.iter().cloned().chain(gallery_images(&self.values))
    }

    /// A page of the type's entities that match the `filters`, in this `order`. The links to its other pages keep both.
    pub async fn of(
        entity_type: &EntityType,
        filters: &PropertyFilters,
        order: &SortOrder,
    ) -> laravel::Result<Paginator<Self>> {
        let entities = Self::query().filter(Self::entity_type_id.eq(entity_type.id));
        let entities = filters
            .conditions()
            .fold(entities, |entities, condition| entities.filter(condition));

        Ok(order
            .sort(entities)
            .paginate(PER_PAGE)
            .await?
            .appends(filters.query())
            .appends(order.query()))
    }

    /// A page of the other entities that name this one, by type in the administrator's order, then by title.
    pub async fn naming(&self) -> laravel::Result<Paginator<Self>> {
        let entities = Self::query()
            .filter(records::ENTITIES.naming(self.id))
            .filter(Self::id.ne(self.id))
            .order_by(db::raw!(
                "(SELECT position FROM entity_types WHERE entity_types.id = entity_type_id)"
            ))
            .order_by(Self::entity_type_id);

        SortOrder::title().sort(entities).paginate(PER_PAGE).await
    }

    /// The paths of the pages of those of `ids` that have one.
    pub async fn pages(ids: &[Ulid]) -> laravel::Result<Vec<String>> {
        let entities = Self::query()
            .with(Self::entity_type)
            .filter(Self::id.is_in(ids))
            .get()
            .await?;

        Ok(entities
            .iter()
            .filter_map(|entity| entity.entity_type.page_of(entity.id))
            .collect())
    }

    /// The first entities of the type whose title has `search` in it, ignoring case and accents, and the hyphens around
    /// the digits of a number, in the order of their sort titles; the first of them all without a search.
    pub async fn options(entity_type: &EntityType, search: &str, except: &[Ulid]) -> laravel::Result<Vec<Self>> {
        let options = Self::query()
            .filter(Self::entity_type_id.eq(entity_type.id))
            .filter(titled(search))
            .filter(!Self::id.is_in(except));

        SortOrder::title().sort(options).limit(OPTIONS).get().await
    }

    /// A page of the type's entities whose title has `search` in it, as for `options`, and that match the `filters`, in
    /// the order of their titles, for an AI assistant.
    pub async fn search(
        entity_type: &EntityType,
        search: &str,
        filters: &PropertyFilters,
        page: u64,
    ) -> laravel::Result<Paginator<Self>> {
        let entities = Self::query()
            .filter(Self::entity_type_id.eq(entity_type.id))
            .filter(titled(search));

        let entities = filters
            .conditions()
            .fold(entities, |entities, condition| entities.filter(condition));

        SortOrder::title().sort(entities).paginate(PER_PAGE).page(page).await
    }

    /// Each entity that `items` name, by id, with the only values the page needs: the fields that a header or a
    /// card shows. `item_types` are all the types, with their properties.
    pub async fn linked_to(items: &[Item], item_types: &[ItemType]) -> laravel::Result<LinkedEntities> {
        Self::linked_to_all((items, item_types), (&[], &[])).await
    }

    /// The same for each entity that `entities`, of `entity_type`, name.
    pub async fn linked_to_entities(entities: &[Self], entity_type: &EntityType) -> laravel::Result<LinkedEntities> {
        Self::linked_to_all((&[], &[]), (entities, slice::from_ref(entity_type))).await
    }

    /// The same for both at once, each with their types.
    pub async fn linked_to_all(
        (items, item_types): (&[Item], &[ItemType]),
        (entities, entity_types): (&[Self], &[EntityType]),
    ) -> laravel::Result<LinkedEntities> {
        let of_items = items.iter().filter_map(|item| {
            let item_type = item_types.iter().find(|item_type| item_type.id == item.item_type_id)?;
            Some(entity_ids(&item_type.properties, &item.values))
        });
        let of_entities = entities.iter().filter_map(|entity| {
            let entity_type = entity_types.iter().find(|one| one.id == entity.entity_type_id)?;
            Some(entity_ids(&entity_type.properties, &entity.values))
        });
        let fields = item_types
            .iter()
            .flat_map(ItemType::entity_fields)
            .chain(entity_types.iter().flat_map(EntityType::entity_fields));

        Self::linked(
            of_items.chain(of_entities).flatten().collect(),
            fields.map(|field| field.property).collect(),
        )
        .await
    }

    /// The entities `ids`, by id, with their values for the properties `fields`.
    async fn linked(ids: Vec<Ulid>, fields: HashSet<Ulid>) -> laravel::Result<LinkedEntities> {
        Ok(Self::query()
            .filter(Self::id.is_in(&ids))
            .get()
            .await?
            .into_iter()
            .map(|entity| {
                let mut values = entity.values.0;
                values.retain(|property, _| fields.contains(property));

                (
                    entity.id,
                    LinkedEntity {
                        title: entity.title,
                        values,
                    },
                )
            })
            .collect())
    }

    /// The entity as the title of another one, or of an item, shows it, with its texts in the formats of the properties
    /// of `entity_type`, its type, which are loaded.
    pub fn shown(&self, entity_type: &EntityType, formats: &Formats) -> LinkedEntity {
        LinkedEntity {
            title: self.title.clone(),
            values: shown_values(&entity_type.properties, &self.values, formats),
        }
    }

    /// The entity as it is, which can't change until the end of the transaction. An item or another entity can still
    /// link to it, as `hold` allows, unlike with `lock_for_update`: two entities that link to each other would each
    /// wait for the other.
    pub async fn lock(id: Ulid) -> laravel::Result<Self> {
        let key = id.to_string();
        db::query!("SELECT id FROM entities WHERE id = {key} FOR NO KEY UPDATE")
            .select()
            .await?;

        Self::find_or_fail(id).await
    }

    /// The type of each of the entities `ids` that exist, by id. None of them can be deleted until the end of the
    /// transaction.
    pub async fn hold(ids: &[Ulid]) -> laravel::Result<HashMap<Ulid, Ulid>> {
        if ids.is_empty() {
            return Ok(HashMap::new());
        }

        let ids: Vec<String> = ids.iter().map(Ulid::to_string).collect();
        let rows =
            db::query!("SELECT id, entity_type_id FROM entities WHERE id IN ({...ids}) ORDER BY id FOR KEY SHARE")
                .select()
                .await?;

        rows.iter()
            .map(|row| Ok((row.try_get("id")?, row.try_get("entity_type_id")?)))
            .collect()
    }

    /// The page of `Entity::of` that holds the entity, without any filter.
    pub async fn page(&self, order: &SortOrder) -> laravel::Result<u64> {
        let entities = Self::query().filter(Self::entity_type_id.eq(self.entity_type_id));

        order.page_of(self.id, entities).await
    }

    /// The title of another entity of the type that is the same as `title`, ignoring case, accents and extra spaces.
    /// `except` is the entity being edited.
    pub async fn same_title(entity_type: Ulid, title: &str, except: Option<Ulid>) -> laravel::Result<Option<String>> {
        let (entity_type, except) = (entity_type.to_string(), except.map(|id| id.to_string()));
        let indexed = indexed(title);

        db::query!(
            r"SELECT title
              FROM entities
              WHERE entity_type_id = {entity_type}
                  AND id IS DISTINCT FROM {except}
                  AND ({indexed}::text IS NULL OR title_key LIKE search_key({indexed}))
                  AND btrim(regexp_replace(title, '[\s\u00a0\u202f\ufeff]+', ' ', 'g')) COLLATE ignore_case_accents
                      = btrim(regexp_replace({title}, '[\s\u00a0\u202f\ufeff]+', ' ', 'g'))
              ORDER BY id
              LIMIT 1"
        )
        .scalar()
        .await
    }

    /// The entities with an image, or one in a gallery, with their type; read a page at a time.
    pub fn with_images() -> impl Stream<Item = laravel::Result<Self>> + Send + Unpin {
        Self::query()
            .with(Self::entity_type)
            .filter(Self::image.is_not_null() | records::ENTITIES.has_gallery())
            .lazy_by_id(100)
    }

    /// The images of the type's entities, but for those of their galleries, which can't change until the end of the
    /// transaction.
    pub async fn hold_images_of(entity_type: Ulid) -> laravel::Result<Vec<Image>> {
        let entities = Self::query()
            .filter(Self::entity_type_id.eq(entity_type))
            .filter(Self::image.is_not_null())
            .order_by(Self::id)
            .lock_for_update()
            .get()
            .await?;

        Ok(entities.into_iter().filter_map(|entity| entity.image).collect())
    }

    /// The images of the galleries of the type's entities.
    pub async fn gallery_images_of(entity_type: Ulid) -> laravel::Result<Vec<Image>> {
        records::ENTITIES.gallery_images(entity_type, None).await
    }

    /// Take the image of each of the type's entities away. The activity log has their number, in the entry of the type,
    /// not an entry for each.
    pub async fn remove_images_of(entity_type: Ulid) -> laravel::Result<()> {
        let entities = Self::query()
            .filter(Self::entity_type_id.eq(entity_type))
            .filter(Self::image.is_not_null());
        update!(entities { image: None }).await?;

        Ok(())
    }

    /// How many entities of each type have an image, by type id; only types with such entities are there.
    pub async fn image_counts() -> laravel::Result<HashMap<Ulid, u64>> {
        let rows = db::query!(
            "SELECT entity_type_id AS key, COUNT(*) AS count
             FROM entities
             WHERE image IS NOT NULL
             GROUP BY entity_type_id"
        )
        .select()
        .await?;

        values::counts(rows)
    }

    /// How many entities use each property, of every type.
    pub async fn property_uses() -> laravel::Result<PropertyUses> {
        records::ENTITIES.property_uses().await
    }

    /// How many entities of each type name each of `entities`, by entity id then by type id: linked through a property,
    /// or associated with another entity as its value. One that only names itself isn't there.
    pub async fn counts_by_entity(entities: &[Ulid]) -> laravel::Result<HashMap<Ulid, HashMap<Ulid, u64>>> {
        records::ENTITIES.counts_by_entity(entities, None).await
    }

    /// The same for two entities of the type, whose properties are loaded, without what either links to the other: a
    /// merge removes these links.
    pub async fn counts_beside(
        pair: [&Self; 2],
        entity_type: &EntityType,
    ) -> laravel::Result<HashMap<Ulid, HashMap<Ulid, u64>>> {
        let mut counts = Self::counts_by_entity(&pair.map(|entity| entity.id)).await?;
        let [first, second] = pair;
        for (entity, other) in [(first, second), (second, first)] {
            if entity_ids(&entity_type.properties, &other.values).contains(&entity.id)
                && let Some(by_type) = counts.get_mut(&entity.id)
                && let Some(count) = by_type.get_mut(&entity_type.id)
            {
                *count -= 1;
                by_type.retain(|_, count| *count > 0);
            }
        }
        counts.retain(|_, by_type| !by_type.is_empty());

        Ok(counts)
    }

    /// Make every link of the other entities to the one that `merge` deletes lead to the one it keeps. Returns how many
    /// changed.
    pub async fn merge_links(merge: Merge) -> laravel::Result<u64> {
        let properties = EntityTypeProperty::query().get().await?;

        records::ENTITIES.merge(merge, &properties).await
    }
}

/// The entities whose title has `search` in it, or `None` for all of them without a search.
fn titled(search: &str) -> Option<Condition> {
    // A title shows an ISBN with hyphens, but a card copies its digits only.
    let number = searched_number(search).map(|number| containing(&number));
    let search = search.trim();
    let pattern = containing(search);

    (!search.is_empty()).then(|| {
        let matches = db::raw!(
            "(title COLLATE ignore_case_accents LIKE {pattern} \
             OR replace(title, '-', '') COLLATE ignore_case_accents LIKE {number})"
        );

        narrowed("title_key", search, matches)
    })
}

/// Every signed-in user adds and edits entities; only those who manage entity types delete them, or merge
/// two, which deletes one.
pub struct EntityPolicy;

#[policy]
impl EntityPolicy {
    pub async fn delete(user: &User, _entity: &Entity) -> laravel::Result<bool> {
        user.has_permission_to(permissions::MANAGE_ENTITY_TYPES).await
    }
}

#[factory(Entity)]
pub struct EntityFactory;

impl EntityFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Entity> {
        create!(Entity {
            entity_type: EntityType::factory(),
            values: PropertyValues::new(),
        })
    }
}

impl ActivityModel for Entity {
    fn get_activitylog_options(&self) -> LogOptions {
        // A change of the image alone changes no value: `actions::entities` records it, and nothing when nothing
        // changed.
        LogName::Entities.options().log_only(["values"]).log_empty_changes()
    }

    // `actions::entities` loads the type with its properties before every write, and adds its title, those of the entities
    // it links to and what happened to the image.
    fn before_activity_logged(&self, activity: &mut ActivityDraft, _event: &str) -> spatie_activitylog::Result<()> {
        let Some(entity_type) = self.entity_type.try_loaded() else {
            return Ok(());
        };

        values::log_type(
            activity,
            ("entity_type_id", entity_type.id),
            &entity_type.singular,
            entity_type.gender,
            entity_type.properties.try_loaded(),
        )
    }
}

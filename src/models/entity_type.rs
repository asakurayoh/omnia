use std::collections::HashMap;

use laravel::auth::policy;
use laravel::db::Builder;
use laravel::model::{Faker, HasMany, IntoCreate, IntoEager, create, factory, model, update};
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use spatie_activitylog::{ActivityDraft, ActivityModel, LogOptions};
use spatie_permission::HasRoles;

use crate::models::item_type::names_by;
use crate::models::{
    AcceptedDeletion, Entity, EntityField, EntityTypeLayout, EntityTypeProperty, FieldChoices, Gender, HeadedType,
    Header, LogName, PropertyFields, SavedProperties, SentProperties, SortTitle, TypeRules, User, named, permissions,
};
use crate::models::{link, property};

/// A kind of entity, the people, companies or places that items refer to, like authors or publishers, defined by an
/// administrator with its own properties.
#[model]
pub struct EntityType {
    pub id: Ulid,
    pub singular: String,
    pub plural: String,
    pub gender: Gender,
    pub slug: String,
    pub position: i32,
    pub header: Header,
    /// What the lists sort by in the order of titles, instead of the title then the subtitle of the header.
    pub sort_title: Option<SortTitle>,
    pub layout: Option<EntityTypeLayout>,
    /// What its properties require of each other.
    pub validation: Option<TypeRules>,
    /// Whether its entities can have an image.
    #[default]
    pub allows_image: bool,
    /// Whether each of its entities has a page of its own.
    #[default]
    pub has_page: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub properties: HasMany<EntityTypeProperty>,
    #[has_many]
    pub entities: HasMany<Entity>,
}

impl EntityType {
    /// Every entity type in the administrator's order, with its properties in theirs.
    pub async fn ordered() -> laravel::Result<Vec<Self>> {
        Self::in_order().with(Self::properties_in_order()).get().await
    }

    /// Every entity type in the administrator's order.
    pub fn in_order() -> Builder<Self> {
        Self::query().order_by(Self::position).order_by(Self::id)
    }

    /// The entity types with these `ids`, which can't change until the end of the transaction.
    pub async fn hold(ids: &[Ulid]) -> laravel::Result<Vec<Self>> {
        Self::hold_all().await?;

        Self::query().filter(Self::id.is_in(ids)).get().await
    }

    /// Keep every entity type as it is until the end of the transaction. All of them at once, by id, even when only
    /// some matter: transactions that lock several one after the other would block each other.
    pub async fn hold_all() -> laravel::Result<()> {
        Self::query().order_by(Self::id).shared_lock().get().await?;

        Ok(())
    }

    /// Keep the other changes of every entity type, and the saves of their entities, waiting until the end of the
    /// transaction, in the same order as `hold_all`: their titles may depend on each other.
    pub async fn lock_all() -> laravel::Result<()> {
        Self::query().order_by(Self::id).lock_for_update().get().await?;

        Ok(())
    }

    /// The names of the `entity_types` with a property that links to each other entity type, or associates its entities
    /// with others, by entity type id, in their order.
    pub fn names_by_entity_type(entity_types: &[Self]) -> HashMap<Ulid, Vec<String>> {
        names_by(entity_types, |entity_type| {
            let mut named = link::named_types(&entity_type.properties);
            named.remove(&entity_type.id);

            (&entity_type.plural, named)
        })
    }

    /// The names of the `entity_types` that show each property of the other ones, in their header or on their cards, by
    /// property id, in their order.
    pub fn names_by_entity_field(entity_types: &[Self]) -> HashMap<Ulid, Vec<String>> {
        names_by(entity_types, |entity_type| {
            let is_own = |id: &Ulid| entity_type.properties.iter().any(|property| property.id == *id);
            let fields = entity_type.entity_fields().map(|field| field.property);

            (&entity_type.plural, fields.filter(|id| !is_own(id)).collect())
        })
    }

    /// The fields that its header and its cards show of the entities it links to; one may be there several times.
    pub fn entity_fields(&self) -> impl Iterator<Item = &EntityField> {
        self.header
            .fields()
            .chain(self.layout.iter().flat_map(EntityTypeLayout::entity_fields))
    }

    /// The other entity types with a property that links to `entity_type`.
    pub async fn linking_to(entity_type: Ulid) -> laravel::Result<Vec<Self>> {
        let ids: Vec<Ulid> = EntityTypeProperty::linking_to(entity_type)
            .pluck(EntityTypeProperty::entity_type_id)
            .await?;

        Self::query()
            .filter(Self::id.is_in(&ids))
            .order_by(Self::id)
            .get()
            .await
    }

    /// The type with this `id`, with its properties in their order.
    pub async fn find_with_properties(id: Ulid) -> laravel::Result<Self> {
        Self::query().with(Self::properties_in_order()).find_or_fail(id).await
    }

    /// The path of the page that lists its entities.
    pub fn page(&self) -> String {
        format!("/entities/{}", self.slug)
    }

    /// The path of the page of one of its entities, when the type gives them one.
    pub fn page_of(&self, entity: Ulid) -> Option<String> {
        self.has_page.then(|| format!("{}/{entity}", self.page()))
    }

    /// The type's properties in their order, to load with it.
    pub fn properties_in_order() -> impl IntoEager<Self> {
        Self::properties.query(|properties| properties.order_by(EntityTypeProperty::position))
    }

    /// The position after the last type, where a new one goes.
    pub async fn next_position() -> laravel::Result<i32> {
        let last: Option<i32> = Self::query().max(Self::position).await?;

        Ok(last.map_or(0, |last| last + 1))
    }

    /// Put the types in the order of `ids`. Types left out keep their position.
    pub async fn reorder(ids: &[Ulid]) -> laravel::Result<()> {
        for (position, id) in (0..).zip(ids) {
            update!(Self::query().filter(Self::id.eq(*id)) { position }).await?;
        }

        Ok(())
    }

    /// Make the type's properties match `fields`, in their order: a field with an `id` updates that property, one
    /// without adds a property, and properties left out are deleted. The values of the entities prevent the same
    /// changes as for an item type (see `ItemType::save_properties`), `delete_values` and `delete_images` included; no
    /// property can be shared. The header drops the properties deleted or no longer fit for it, unless that leaves a
    /// template without a title, the sort title those that no longer fit it, and the layout the properties deleted; the
    /// header and the layout drop the fields that the entities no longer have. A new property isn't placed. The rules
    /// change as those of an item type. Run it in a transaction, as `actions::entity_types` does: a field that fails
    /// returns the validation error after earlier fields were written. New properties take their ids from `new_ids`, in
    /// their order, then fresh ones.
    pub async fn save_properties(
        &mut self,
        SentProperties { fields, validation }: SentProperties,
        new_ids: impl IntoIterator<Item = Ulid>,
        delete_values: &[AcceptedDeletion],
        delete_images: &[AcceptedDeletion],
    ) -> laravel::Result<SavedProperties> {
        if let Some(index) = fields.iter().position(PropertyFields::is_shared) {
            invalid!(format!("properties.{index}.shared_property_id") => "errors.invalid");
        }
        let existing = self.properties().order_by(EntityTypeProperty::position).get().await?;
        let mut saved = property::save_all(self.id, existing, fields, new_ids, delete_values, delete_images).await?;
        let validation = match validation {
            Some(rules) => TypeRules::resolve(rules, &named(&self.properties().get().await?))?,
            None => self.validation.clone(),
        };
        saved.titles = self.fit_to_properties(validation).await?;

        Ok(saved)
    }

    /// Take out of the header, the sort title, the layout and the rules what no longer fits the type's properties, or
    /// those of the entity types they link to. One update for all, so that a save that changes several is one entry of
    /// the activity log. Returns whether the header or the sort title changed.
    pub async fn forget_properties_gone(&mut self) -> laravel::Result<bool> {
        let validation = self.validation.clone();

        self.fit_to_properties(validation).await
    }

    /// The same, with these rules in place of its own.
    async fn fit_to_properties(&mut self, validation: Option<TypeRules>) -> laravel::Result<bool> {
        let properties = self.properties().get().await?;
        let choices = FieldChoices::linked_by(&named(&properties)).await?;

        let mut header = self.header.clone();
        let header_changed = header.keep_only(&properties, &choices)?;
        let sort_title = self
            .sort_title
            .clone()
            .and_then(|sort_title| sort_title.keeping(&properties));
        let titles_changed = header_changed || sort_title != self.sort_title;
        let layout = self
            .layout
            .clone()
            .and_then(|layout| layout.keeping(&properties, &choices));
        let validation = validation.and_then(|rules| rules.keeping(&properties));
        if titles_changed || layout != self.layout || validation != self.validation {
            update!(self {
                header,
                sort_title,
                layout,
                validation,
            })
            .await?;
        }

        Ok(titles_changed)
    }
}

impl HeadedType for EntityType {
    type Property = EntityTypeProperty;

    fn id(&self) -> Ulid {
        self.id
    }

    fn header(&self) -> &Header {
        &self.header
    }

    fn sort_title(&self) -> Option<&SortTitle> {
        self.sort_title.as_ref()
    }

    fn own_properties(&self) -> &[EntityTypeProperty] {
        &self.properties
    }
}

#[factory(EntityType)]
pub struct EntityTypeFactory;

impl EntityTypeFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<EntityType> {
        let singular = fake.word();
        create!(EntityType {
            plural: format!("{singular}s"),
            singular,
            gender: Gender::Masculine,
            slug: fake.unique().slug(),
            position: 0,
            header: Header::default(),
        })
    }
}

impl ActivityModel for EntityType {
    fn get_activitylog_options(&self) -> LogOptions {
        LogName::EntityTypes.options().log_only([
            "singular",
            "plural",
            "gender",
            "slug",
            "header",
            "sort_title",
            "layout",
            "validation",
            "allows_image",
            "has_page",
        ])
    }

    // The log shows the name the type had then, even once it's renamed or deleted, and the number of entities deleted
    // with it, which `actions::entity_types::delete` counts. Reading a count that wasn't loaded panics, but a loaded one
    // serializes as `entities_count`.
    fn before_activity_logged(&self, activity: &mut ActivityDraft, _event: &str) -> spatie_activitylog::Result<()> {
        activity.properties.insert("name".into(), self.plural.clone().into());
        if let Some(entities) = serde_json::to_value(self)?.get("entities_count") {
            activity.properties.insert("entities".into(), entities.clone());
        }

        Ok(())
    }
}

/// Only users allowed to manage entity types define them.
pub struct EntityTypePolicy;

#[policy]
impl EntityTypePolicy {
    pub async fn manage(user: &User) -> laravel::Result<bool> {
        user.has_permission_to(permissions::MANAGE_ENTITY_TYPES).await
    }
}

use std::collections::{HashMap, HashSet};

use laravel::auth::policy;
use laravel::db::Builder;
use laravel::model::{Faker, HasMany, IntoCreate, IntoEager, create, factory, model, update};
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};
use spatie_activitylog::{ActivityDraft, ActivityModel, LogOptions};
use spatie_permission::HasRoles;

use crate::models::{
    AcceptedDeletion, EntityField, FieldChoices, HeadedType, Header, Item, ItemTypeLayout, ItemTypeProperty, LogName,
    PropertyFields, SavedProperties, SentProperties, SharedProperty, SortTitle, TypeRules, User, named, permissions,
};
use crate::models::{link, property};
use crate::support::messages::naming;

/// The grammatical gender of a type's name, so French text can say « Nouvelle figurine » or « Nouveau livre ».
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Gender {
    Masculine,
    Feminine,
}

/// A kind of item, like books, DVDs, vinyls or figurines, defined by an administrator with its own properties.
#[model]
pub struct ItemType {
    pub id: Ulid,
    pub singular: String,
    pub plural: String,
    pub gender: Gender,
    pub slug: String,
    pub position: i32,
    pub header: Header,
    /// What the lists sort by in the order of titles, instead of the title then the subtitle of the header.
    pub sort_title: Option<SortTitle>,
    pub layout: Option<ItemTypeLayout>,
    /// What its properties require of each other.
    pub validation: Option<TypeRules>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub properties: HasMany<ItemTypeProperty>,
    #[has_many]
    pub items: HasMany<Item>,
}

impl ItemType {
    /// Every item type in the administrator's order, with its properties in theirs.
    pub async fn ordered() -> laravel::Result<Vec<Self>> {
        Self::in_order().with(Self::properties_in_order()).get().await
    }

    /// Every item type in the administrator's order.
    pub fn in_order() -> Builder<Self> {
        Self::query().order_by(Self::position).order_by(Self::id)
    }

    /// The type with this `id`, with its properties in their order.
    pub async fn find_with_properties(id: Ulid) -> laravel::Result<Self> {
        Self::query().with(Self::properties_in_order()).find_or_fail(id).await
    }

    /// The path of the page that lists the user's items of the type.
    pub fn page(&self) -> String {
        format!("/collection/{}", self.slug)
    }

    /// The type's properties in their order, to load with it.
    pub fn properties_in_order() -> impl IntoEager<Self> {
        Self::properties.query(|properties| properties.order_by(ItemTypeProperty::position))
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

    /// The names of the `item_types` with a property that links to each entity type, or associates its entities with
    /// others, by entity type id, in their order.
    pub fn names_by_entity_type(item_types: &[Self]) -> HashMap<Ulid, Vec<String>> {
        names_by(item_types, |item_type| {
            (&item_type.plural, link::named_types(&item_type.properties))
        })
    }

    /// The names of the `item_types` that show each property of the entity types, in their header or on their cards, by
    /// property id, in their order.
    pub fn names_by_entity_field(item_types: &[Self]) -> HashMap<Ulid, Vec<String>> {
        names_by(item_types, |item_type| {
            let fields = item_type.entity_fields().map(|field| field.property);

            (&item_type.plural, fields.collect())
        })
    }

    /// The fields that its header and its cards show of the entities it links to; one may be there several times.
    pub fn entity_fields(&self) -> impl Iterator<Item = &EntityField> {
        self.header
            .fields()
            .chain(self.layout.iter().flat_map(ItemTypeLayout::entity_fields))
    }

    /// The item types with a property that links to `entity_type`, which can't change until the end of the transaction.
    pub async fn hold_linking_to(entity_type: Ulid) -> laravel::Result<Vec<Self>> {
        let ids: Vec<Ulid> = ItemTypeProperty::query()
            .filter(ItemTypeProperty::entity_type_id.eq(entity_type))
            .pluck(ItemTypeProperty::item_type_id)
            .await?;

        Self::hold(&ids).await
    }

    /// Keep the other changes of every item type, and the saves of their items, waiting until the end of the
    /// transaction. By id, and before the entity types, like the changes of an entity type.
    pub async fn lock_all() -> laravel::Result<()> {
        Self::query().order_by(Self::id).lock_for_update().get().await?;

        Ok(())
    }

    /// The item types with these `ids`, which can't change until the end of the transaction.
    pub async fn hold(ids: &[Ulid]) -> laravel::Result<Vec<Self>> {
        Self::query()
            .filter(Self::id.is_in(ids))
            .order_by(Self::id)
            .lock_for_update()
            .get()
            .await
    }

    /// Make the type's properties match `fields`, in their order: a field with an `id` updates that property, one
    /// without adds a property, and properties left out are deleted. A property that an item has a value for can't be
    /// deleted, nor change kind or entity type, and one that links an item to several entities keeps allowing it. One
    /// that links to items keeps the types of those that are linked to, whether it's two-way and whether it has another
    /// label. The header drops the properties deleted or no longer fit for it, unless that leaves a template without a
    /// title, and the fields of a property that links to another entity type, or to none; the sort title drops those
    /// that no longer fit it, and the layout these fields too, and the properties deleted; a new property is in no
    /// area. The rules drop the same properties, and each goes once it has too few left; those of the form replace
    /// them. Run it in a transaction, as `actions::item_types` does: a field that fails returns the validation error
    /// after earlier fields were written. New properties take their ids from `new_ids`, in their order, then fresh
    /// ones. A change that no longer fits the values associated with the entities of a property deletes them, once
    /// `delete_values` accepts as many, and deleting a gallery deletes its images, once `delete_images` does. A
    /// property that is shared takes everything but whether it's required from the shared one, and a field with `share`
    /// makes one of it.
    pub async fn save_properties(
        &mut self,
        SentProperties { mut fields, validation }: SentProperties,
        new_ids: impl IntoIterator<Item = Ulid>,
        delete_values: &[AcceptedDeletion],
        delete_images: &[AcceptedDeletion],
    ) -> laravel::Result<SavedProperties> {
        let existing = self.properties().order_by(ItemTypeProperty::position).get().await?;
        SharedProperty::fill(&mut fields, &existing).await?;
        self.check_shared_slugs(&fields)?;
        let mut saved = property::save_all(self.id, existing, fields, new_ids, delete_values, delete_images).await?;
        let validation = match validation {
            Some(rules) => TypeRules::resolve(rules, &named(&self.properties().get().await?))?,
            None => self.validation.clone(),
        };
        saved.titles = self.fit_to_properties(validation).await?;

        Ok(saved)
    }

    /// Refuse a shared property, or one about to be, whose slug another property of the type has. The message names the
    /// type, since the slug is the same in every other one.
    fn check_shared_slugs(&self, fields: &[PropertyFields]) -> laravel::Result<()> {
        for (index, field) in fields.iter().enumerate() {
            let is_taken = || fields.iter().filter(|other| other.slug == field.slug).count() > 1;
            if field.is_shared() && is_taken() {
                invalid!(format!("properties.{index}.slug") => naming("errors.slug_taken_in", [self.plural.as_str()]));
            }
        }

        Ok(())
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

/// The names of the `types` by each of the ids that go with them, in their order; `named` gives both.
pub(super) fn names_by<'a, T>(
    types: &'a [T],
    named: impl Fn(&'a T) -> (&'a String, HashSet<Ulid>),
) -> HashMap<Ulid, Vec<String>> {
    let mut names: HashMap<Ulid, Vec<String>> = HashMap::new();
    for (name, ids) in types.iter().map(named) {
        for id in ids {
            names.entry(id).or_default().push(name.clone());
        }
    }

    names
}

impl HeadedType for ItemType {
    type Property = ItemTypeProperty;

    fn id(&self) -> Ulid {
        self.id
    }

    fn header(&self) -> &Header {
        &self.header
    }

    fn sort_title(&self) -> Option<&SortTitle> {
        self.sort_title.as_ref()
    }

    fn own_properties(&self) -> &[ItemTypeProperty] {
        &self.properties
    }
}

#[factory(ItemType)]
pub struct ItemTypeFactory;

impl ItemTypeFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ItemType> {
        let singular = fake.word();
        create!(ItemType {
            plural: format!("{singular}s"),
            singular,
            gender: Gender::Masculine,
            slug: fake.unique().slug(),
            position: 0,
            header: Header::default(),
        })
    }
}

impl ActivityModel for ItemType {
    fn get_activitylog_options(&self) -> LogOptions {
        LogName::ItemTypes.options().log_only([
            "singular",
            "plural",
            "gender",
            "slug",
            "header",
            "sort_title",
            "layout",
            "validation",
        ])
    }

    // The log shows the name the type had then, even once it's renamed or deleted, and the number of items deleted
    // with it, which `actions::item_types::delete` counts. Reading a count that wasn't loaded panics, but a loaded one
    // serializes as `items_count`.
    fn before_activity_logged(&self, activity: &mut ActivityDraft, _event: &str) -> spatie_activitylog::Result<()> {
        activity.properties.insert("name".into(), self.plural.clone().into());
        if let Some(items) = serde_json::to_value(self)?.get("items_count") {
            activity.properties.insert("items".into(), items.clone());
        }

        Ok(())
    }
}

/// Only users allowed to manage item types define them.
pub struct ItemTypePolicy;

#[policy]
impl ItemTypePolicy {
    pub async fn manage(user: &User) -> laravel::Result<bool> {
        user.has_permission_to(permissions::MANAGE_ITEM_TYPES).await
    }
}

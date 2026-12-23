use laravel::auth::policy;
use laravel::db::Builder;
use laravel::model::{Faker, HasMany, IntoCreate, IntoEager, create, factory, model, update};
use laravel::prelude::*;
use laravel::str::{self, Ulid};
use laravel::time::Timestamp;
use laravel::validation::invalid;
use spatie_activitylog::{ActivityDraft, ActivityModel, LogOptions};
use spatie_permission::HasRoles;

use crate::models::{
    Entity, EntityTypeLayout, EntityTypeProperty, FieldChoices, Gender, Header, LinkedEntities, LogName,
    PropertyChanges, PropertyFields, PropertyKind, PropertyValues, User, permissions, shown_values,
};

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
    pub layout: Option<EntityTypeLayout>,
    /// Whether its entities can have an image.
    #[default]
    pub allows_image: bool,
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
        Self::query()
            .filter(Self::id.is_in(ids))
            .order_by(Self::id)
            .shared_lock()
            .get()
            .await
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
    /// without adds a property, and properties left out are deleted. A property that an entity has a value for can't be
    /// deleted nor change kind, and none can link to other entities or be shared. The header drops the properties
    /// deleted or no longer fit for it, unless that leaves a template without a title, and the layout drops the
    /// properties deleted; a new property isn't placed. A header that changes, or a format, gives the entities their
    /// new titles. Run it in a transaction, as `actions::entity_types` does: a field that fails returns the validation
    /// error after earlier fields were written. New properties take their ids from `new_ids`, in their order, then
    /// fresh ones.
    pub async fn save_properties(
        &mut self,
        fields: Vec<PropertyFields>,
        new_ids: impl IntoIterator<Item = Ulid>,
    ) -> laravel::Result<()> {
        if let Some(index) = fields.iter().position(|field| field.kind == PropertyKind::Entity) {
            invalid!(format!("properties.{index}.kind") => "errors.invalid");
        }
        if let Some(index) = fields.iter().position(PropertyFields::is_shared) {
            invalid!(format!("properties.{index}.shared_property_id") => "errors.invalid");
        }
        let used = Entity::counts_by_property(Some(self.id)).await?.into_keys().collect();
        let changes = PropertyChanges::between(self.properties().get().await?, fields, &used)?;
        for (index, (field, property)) in changes.saved.iter().enumerate() {
            if property
                .as_ref()
                .is_some_and(|property| property.kind != field.kind && used.contains(&property.id))
            {
                invalid!(format!("properties.{index}.kind") => "errors.property_in_use");
            }
        }
        let formats_changed = changes.change_formats();

        // One by one rather than in one query, so that the activity log records each deletion...
        for property in changes.removed {
            property.delete().await?;
        }

        let mut new_ids = new_ids.into_iter();
        for (position, (field, property)) in (0..).zip(changes.saved) {
            match property {
                Some(mut property) => {
                    update!(property {
                        label: field.label,
                        slug: field.slug,
                        kind: field.kind,
                        required: field.required,
                        rules: field.rules,
                        position,
                    })
                    .await?;
                }
                None => {
                    create!(self.properties() {
                        id: new_ids.next().unwrap_or_else(str::ulid),
                        label: field.label,
                        slug: field.slug,
                        kind: field.kind,
                        required: field.required,
                        rules: field.rules,
                        position,
                    })
                    .await?;
                }
            }
        }

        let header_changed = self.forget_properties_gone().await?;
        if header_changed || formats_changed {
            Entity::refresh_titles(self).await?;
        }

        Ok(())
    }

    /// The title that the type's header gives to an entity with these `values`, in the formats of its `properties`.
    pub fn title_of(&self, properties: &[EntityTypeProperty], values: &PropertyValues) -> Option<String> {
        self.header
            .title(&shown_values(properties, values), &LinkedEntities::new())
    }

    /// One update for the header and the layout, so that a save that changes both is one entry of the activity log.
    /// Returns whether the header changed.
    async fn forget_properties_gone(&mut self) -> laravel::Result<bool> {
        let properties = self.properties().get().await?;

        let mut header = self.header.clone();
        let header_changed = header.keep_only(&properties, &FieldChoices::default())?;
        let layout = self.layout.clone().and_then(|layout| layout.keeping(&properties));
        if header_changed || layout != self.layout {
            update!(self { header, layout }).await?;
        }

        Ok(header_changed)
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
            "layout",
            "allows_image",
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

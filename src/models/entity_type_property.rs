use laravel::db::Builder;
use laravel::model::{HasMany, create, model, update};
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::time::Timestamp;
use spatie_activitylog::{ActivityDraft, ActivityModel, LogOptions};

use crate::models::link::names_entity_type;
use crate::models::records::{self, Records};
use crate::models::{
    Entity, LinkValue, LogName, NumberFilter, PropertyFields, PropertyKind, PropertyRules, TypeProperty,
};

/// One field of the entities of a type, like the country of a publisher.
#[model]
pub struct EntityTypeProperty {
    pub id: Ulid,
    #[serde(skip)]
    pub entity_type_id: Ulid,
    pub label: String,
    pub slug: String,
    pub kind: PropertyKind,
    pub required: bool,
    /// The type of the entities it links to, only for `PropertyKind::Entity`; it can be its own. The page and the forms
    /// call it `entity_type_id`, as for a property of an item type.
    #[serde(rename = "entity_type_id")]
    pub linked_entity_type_id: Option<Ulid>,
    /// Whether an entity may link to several entities.
    #[default]
    pub multiple: bool,
    /// What it associates with each entity, only when an entity may link to several.
    pub link_value: Option<LinkValue>,
    /// What its values must respect.
    pub rules: Option<PropertyRules>,
    /// Whether the lists have a filter for it.
    #[default]
    pub filterable: bool,
    /// How the filter of a number starts; the other kinds keep the default.
    #[default]
    pub default_filter: NumberFilter,
    /// Whether the lists can be sorted by it.
    #[default]
    pub sortable: bool,
    #[serde(skip)]
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    /// The entities of its type, to count those that lose their values when it changes.
    #[has_many(foreign_key = "entity_type_id", local_key = "entity_type_id")]
    pub entities: HasMany<Entity>,
}

impl EntityTypeProperty {
    /// The properties that link to the entities of a type, or associate them with others, but for its own: the type
    /// can't be deleted.
    pub fn linking_to(entity_type: Ulid) -> Builder<Self> {
        Self::query()
            .filter(names_entity_type(
                Self::linked_entity_type_id.eq(entity_type),
                entity_type,
            ))
            .filter(Self::entity_type_id.ne(entity_type))
    }
}

impl TypeProperty for EntityTypeProperty {
    fn id(&self) -> Ulid {
        self.id
    }

    fn label(&self) -> &str {
        &self.label
    }

    fn slug(&self) -> &str {
        &self.slug
    }

    fn kind(&self) -> PropertyKind {
        self.kind
    }

    fn required(&self) -> bool {
        self.required
    }

    fn rules(&self) -> Option<&PropertyRules> {
        self.rules.as_ref()
    }

    fn filterable(&self) -> bool {
        self.filterable
    }

    fn sortable(&self) -> bool {
        self.sortable
    }

    fn entity_type(&self) -> Option<Ulid> {
        self.linked_entity_type_id
    }

    fn multiple(&self) -> bool {
        self.multiple
    }

    fn link_value(&self) -> Option<&LinkValue> {
        self.link_value.as_ref()
    }

    fn owner(&self) -> Ulid {
        self.entity_type_id
    }

    fn records() -> &'static Records {
        &records::ENTITIES
    }

    async fn load_lost_values(&mut self) -> laravel::Result<()> {
        let has_values = match self.kind {
            PropertyKind::Gallery => records::ENTITIES.has_value(self.id),
            _ => records::ENTITIES.has_link_values(self.id),
        };

        self.load_count(Self::entities.query(|entities| entities.filter(has_values)))
            .await
    }

    fn lost_values(&self) -> u64 {
        self.entities.count()
    }

    async fn add(owner: Ulid, id: Ulid, fields: PropertyFields, position: i32) -> laravel::Result<()> {
        create!(Self {
            id,
            entity_type_id: owner,
            filterable: fields.is_filterable(),
            label: fields.label,
            slug: fields.slug,
            kind: fields.kind,
            required: fields.required,
            linked_entity_type_id: fields.entity_type_id,
            multiple: fields.multiple,
            link_value: fields.link_value,
            rules: fields.rules,
            default_filter: fields.default_filter,
            sortable: fields.sortable,
            position,
        })
        .await?;

        Ok(())
    }

    async fn change(&mut self, fields: PropertyFields, position: i32) -> laravel::Result<()> {
        update!(self {
            filterable: fields.is_filterable(),
            label: fields.label,
            slug: fields.slug,
            kind: fields.kind,
            required: fields.required,
            linked_entity_type_id: fields.entity_type_id,
            multiple: fields.multiple,
            link_value: fields.link_value,
            rules: fields.rules,
            default_filter: fields.default_filter,
            sortable: fields.sortable,
            position,
        })
        .await
    }

    async fn remove(self) -> laravel::Result<()> {
        self.delete().await
    }
}

impl ActivityModel for EntityTypeProperty {
    fn get_activitylog_options(&self) -> LogOptions {
        LogName::EntityTypes.options().log_only([
            "label",
            "slug",
            "kind",
            "required",
            "linked_entity_type_id",
            "multiple",
            "link_value",
            "rules",
            "filterable",
            "default_filter",
            "sortable",
        ])
    }

    // The log names the property even once it's gone, and its type while the type exists. When a change deletes the
    // values associated with its entities, or a deletion the images of a gallery, a loaded count of those that lose
    // them serializes as `entities_count`.
    fn before_activity_logged(&self, activity: &mut ActivityDraft, _event: &str) -> spatie_activitylog::Result<()> {
        activity.properties.insert("name".into(), self.label.clone().into());
        activity
            .properties
            .insert("entity_type_id".into(), self.entity_type_id.to_string().into());
        let entities = serde_json::to_value(self)?["entities_count"].as_u64();
        if let Some(entities) = entities.filter(|entities| *entities > 0) {
            activity.properties.insert("values_deleted".into(), entities.into());
        }

        Ok(())
    }
}

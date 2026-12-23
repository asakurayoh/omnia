use laravel::db::Builder;
use laravel::model::{HasMany, model, update};
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::time::Timestamp;
use serde_json::Value;
use spatie_activitylog::{ActivityDraft, ActivityModel, LogOptions, Model, ModelRef};

use crate::models::link::names_entity_type;
use crate::models::{
    Item, ItemType, Link, LinkValue, LogName, PropertyFields, PropertyKind, PropertyRules, TypeProperty, entity_id,
};

/// One field of the items of a type, like the author of a book.
#[model]
pub struct ItemTypeProperty {
    pub id: Ulid,
    #[serde(skip)]
    pub item_type_id: Ulid,
    /// The shared property it uses, which it has a copy of: see [`SharedProperty`]. Only `required` and `position` are
    /// then its own.
    pub shared_property_id: Option<Ulid>,
    pub label: String,
    pub slug: String,
    pub kind: PropertyKind,
    pub required: bool,
    /// The type of the entities it links to, only for `PropertyKind::Entity`.
    pub entity_type_id: Option<Ulid>,
    /// Whether an item may link to several entities.
    #[default]
    pub multiple: bool,
    /// What it associates with each entity, only when an item may link to several.
    pub link_value: Option<LinkValue>,
    /// What its values must respect.
    pub rules: Option<PropertyRules>,
    #[serde(skip)]
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    /// The items of its type, to count those that lose their values when it changes.
    #[has_many(foreign_key = "item_type_id", local_key = "item_type_id")]
    pub items: HasMany<Item>,
}

impl ItemTypeProperty {
    /// The properties that link to the entities of a type, or associate them with others: the type can't be deleted.
    pub fn linking_to(entity_type: Ulid) -> Builder<Self> {
        Self::query().filter(names_entity_type(Self::entity_type_id.eq(entity_type), entity_type))
    }

    /// Change the property to `fields`, once checked. What a shared property doesn't give is apart.
    pub async fn save_fields(&mut self, fields: &PropertyFields, required: bool, position: i32) -> laravel::Result<()> {
        update!(self {
            shared_property_id: fields.shared_property_id,
            label: &fields.label,
            slug: &fields.slug,
            kind: fields.kind,
            required,
            entity_type_id: fields.entity_type_id,
            multiple: fields.multiple,
            link_value: &fields.link_value,
            rules: &fields.rules,
            position,
        })
        .await
    }

    /// The change of `fields` that the values of the items prevent, if any: another kind or entity type once the
    /// property is `used`, or a single value once an item has `several`.
    pub fn refused_change(&self, fields: &PropertyFields, used: bool, several: bool) -> Option<RefusedChange> {
        if used && fields.kind != self.kind {
            Some(RefusedChange::Kind)
        } else if used && fields.entity_type_id != self.entity_type_id {
            Some(RefusedChange::EntityType)
        } else if several && !fields.multiple {
            Some(RefusedChange::SingleValue)
        } else {
            None
        }
    }

    /// Whether the values associated with its entities no longer fit once `link_value` replaces its own. Their number
    /// of items is then the count of `items`.
    pub async fn load_lost_values(&mut self, link_value: Option<&LinkValue>) -> laravel::Result<bool> {
        if self
            .link_value
            .as_ref()
            .is_none_or(|current| current.keeps_values(link_value))
        {
            return Ok(false);
        }
        let has_values = Item::has_link_values(self.id);
        self.load_count(Self::items.query(|items| items.filter(has_values)))
            .await?;

        Ok(true)
    }

    /// The entities that `value`, of this property, names: those it links to, and those associated with them.
    pub fn entities_in(&self, value: &Value) -> Vec<Ulid> {
        if self.kind != PropertyKind::Entity {
            return Vec::new();
        }
        let associates_entities = self
            .link_value
            .as_ref()
            .is_some_and(|link_value| link_value.kind == PropertyKind::Entity);

        value
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Link::read)
            .flat_map(|link| {
                let associated = link.value.as_ref().filter(|_| associates_entities).and_then(entity_id);
                [Some(link.entity), associated]
            })
            .flatten()
            .collect()
    }
}

impl TypeProperty for ItemTypeProperty {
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

    fn entity_type(&self) -> Option<Ulid> {
        self.entity_type_id
    }
}

/// What of a property the values of items keep from changing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefusedChange {
    Kind,
    EntityType,
    SingleValue,
}

impl RefusedChange {
    /// The field of `PropertyFields` that would change.
    pub fn field(self) -> &'static str {
        match self {
            Self::Kind => "kind",
            Self::EntityType => "entity_type_id",
            Self::SingleValue => "multiple",
        }
    }
}

impl ActivityModel for ItemTypeProperty {
    fn get_activitylog_options(&self) -> LogOptions {
        LogName::ItemTypes.options().log_only([
            "shared_property_id",
            "label",
            "slug",
            "kind",
            "required",
            "entity_type_id",
            "multiple",
            "link_value",
            "rules",
        ])
    }

    // The log names the property even once it's gone, and its type while the type exists. When a change deletes the
    // values associated with its entities, `ItemType::save_properties` counts the items that lose them; a loaded count
    // serializes as `items_count`. A type that starts or stops using a shared property is what the entry is about.
    fn before_activity_logged(&self, activity: &mut ActivityDraft, event: &str) -> spatie_activitylog::Result<()> {
        activity.properties.insert("name".into(), self.label.clone().into());
        activity
            .properties
            .insert("item_type_id".into(), self.item_type_id.to_string().into());
        let items = serde_json::to_value(self)?["items_count"].as_u64();
        if let Some(items) = items.filter(|items| *items > 0) {
            activity.properties.insert("values_deleted".into(), items.into());
        }
        let shared_event = match event {
            "created" => Some("shared_property_added"),
            "deleted" => Some("shared_property_removed"),
            _ => None,
        };
        if let Some(event) = shared_event.filter(|_| self.shared_property_id.is_some()) {
            activity.event = Some(event.into());
            activity.description = event.into();
            activity.subject = Some(ModelRef::new(ItemType::META.morph, self.item_type_id));
        }

        Ok(())
    }
}

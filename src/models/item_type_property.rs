use laravel::db::{self, Builder};
use laravel::model::{HasMany, model};
use laravel::str::Ulid;
use laravel::time::Timestamp;
use serde_json::Value;
use spatie_activitylog::{ActivityDraft, ActivityModel, LogOptions};

use crate::models::{Item, Link, LinkValue, LogName, PropertyKind, PropertyRules, TypeProperty, entity_id};

/// One field of the items of a type, like the author of a book.
#[model]
pub struct ItemTypeProperty {
    pub id: Ulid,
    #[serde(skip)]
    pub item_type_id: Ulid,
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
        let id = entity_type.to_string();

        Self::query().filter(Self::entity_type_id.eq(entity_type) | db::raw!("link_value ->> 'entity_type_id' = {id}"))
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

impl ActivityModel for ItemTypeProperty {
    fn get_activitylog_options(&self) -> LogOptions {
        LogName::ItemTypes.options().log_only([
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
    // serializes as `items_count`.
    fn before_activity_logged(&self, activity: &mut ActivityDraft, _event: &str) -> spatie_activitylog::Result<()> {
        activity.properties.insert("name".into(), self.label.clone().into());
        activity
            .properties
            .insert("item_type_id".into(), self.item_type_id.to_string().into());
        let items = serde_json::to_value(self)?["items_count"].as_u64();
        if let Some(items) = items.filter(|items| *items > 0) {
            activity.properties.insert("values_deleted".into(), items.into());
        }

        Ok(())
    }
}

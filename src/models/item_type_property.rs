use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;
use spatie_activitylog::{ActivityDraft, ActivityModel, LogOptions};

use crate::models::{LogName, PropertyKind, TypeProperty};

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
    #[serde(skip)]
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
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
}

impl ActivityModel for ItemTypeProperty {
    fn get_activitylog_options(&self) -> LogOptions {
        LogName::ItemTypes
            .options()
            .log_only(["label", "slug", "kind", "required", "entity_type_id", "multiple"])
    }

    // The log names the property even once it's gone, and its type while the type exists.
    fn before_activity_logged(&self, activity: &mut ActivityDraft, _event: &str) -> spatie_activitylog::Result<()> {
        activity.properties.insert("name".into(), self.label.clone().into());
        activity
            .properties
            .insert("item_type_id".into(), self.item_type_id.to_string().into());

        Ok(())
    }
}

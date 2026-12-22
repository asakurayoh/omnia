use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;
use spatie_activitylog::{ActivityDraft, ActivityModel, LogOptions};

use crate::models::{LogName, PropertyKind, PropertyRules, TypeProperty};

/// One field of the entities of a type, like the nationality of an author.
#[model]
pub struct EntityTypeProperty {
    pub id: Ulid,
    #[serde(skip)]
    pub entity_type_id: Ulid,
    pub label: String,
    pub slug: String,
    pub kind: PropertyKind,
    pub required: bool,
    /// What its values must respect.
    pub rules: Option<PropertyRules>,
    #[serde(skip)]
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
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
}

impl ActivityModel for EntityTypeProperty {
    fn get_activitylog_options(&self) -> LogOptions {
        LogName::EntityTypes
            .options()
            .log_only(["label", "slug", "kind", "required", "rules"])
    }

    // The log names the property even once it's gone, and its type while the type exists.
    fn before_activity_logged(&self, activity: &mut ActivityDraft, _event: &str) -> spatie_activitylog::Result<()> {
        activity.properties.insert("name".into(), self.label.clone().into());
        activity
            .properties
            .insert("entity_type_id".into(), self.entity_type_id.to_string().into());

        Ok(())
    }
}

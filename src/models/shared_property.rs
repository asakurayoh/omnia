use laravel::db::{self, Builder};
use laravel::model::{HasMany, create, model};
use laravel::str::Ulid;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use spatie_activitylog::{ActivityDraft, ActivityModel, LogOptions};

use crate::models::link::names_entity_type;
use crate::models::{
    ItemTypeProperty, LinkValue, LinkedItemTypes, LogName, NumberFilter, PropertyFields, PropertyKind, PropertyRules,
};

/// A property defined once, for any item type to use, like the year of books, records and films. The property of each
/// type that uses it has a copy of all this, which `actions::shared_properties` keeps up to date: whatever reads the
/// properties of a type doesn't know the difference. Only whether it's required, and its place, are the type's own.
#[model]
pub struct SharedProperty {
    pub id: Ulid,
    pub label: String,
    pub slug: String,
    pub kind: PropertyKind,
    /// The type of the entities it links to, only for `PropertyKind::Entity`.
    pub entity_type_id: Option<Ulid>,
    /// Whether an item may link to several entities, or to several items.
    #[default]
    pub multiple: bool,
    /// The types of the items it can link to, only for `PropertyKind::Item`.
    pub linked_item_types: Option<LinkedItemTypes>,
    /// Whether its links show on both items, only when it's shared.
    #[default]
    pub two_way: bool,
    /// What the other item calls a two-way link; without it, both have the same label.
    pub other_label: Option<String>,
    /// What it associates with each entity, only when an item may link to several.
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
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    /// The property of each type that uses it.
    #[has_many]
    pub properties: HasMany<ItemTypeProperty>,
}

impl SharedProperty {
    /// Every shared property, oldest first.
    pub async fn ordered() -> laravel::Result<Vec<Self>> {
        Self::query().order_by(Self::id).get().await
    }

    /// Those that link to the entities of a type, or associate them with others: the type can't be deleted.
    pub fn linking_to(entity_type: Ulid) -> Builder<Self> {
        Self::query().filter(names_entity_type(Self::entity_type_id.eq(entity_type), entity_type))
    }

    /// This one as it is, which can't change until the end of the transaction. Not with `lock_for_update`, which a save
    /// of the links of a two-way property would wait for, because of its foreign key, while this waits for the item
    /// types.
    pub async fn lock(id: Ulid) -> laravel::Result<Self> {
        let key = id.to_string();
        db::query!("SELECT id FROM shared_properties WHERE id = {key} FOR NO KEY UPDATE")
            .select()
            .await?;

        Self::find_or_fail(id).await
    }

    /// Every one, the same way, for what takes an item type off those that link to its items.
    pub async fn lock_all() -> laravel::Result<Vec<Self>> {
        db::query!("SELECT id FROM shared_properties ORDER BY id FOR NO KEY UPDATE")
            .select()
            .await?;

        Self::ordered().await
    }

    /// Keep those that `fields` name as they are until the end of the transaction. Before locking an item type, in the
    /// order that `actions::shared_properties` takes the locks, so that the two don't block each other.
    pub async fn hold(fields: &[PropertyFields]) -> laravel::Result<()> {
        let ids: Vec<Ulid> = fields.iter().filter_map(|field| field.shared_property_id).collect();
        if !ids.is_empty() {
            Self::query()
                .filter(Self::id.is_in(&ids))
                .order_by(Self::id)
                .shared_lock()
                .get()
                .await?;
        }

        Ok(())
    }

    /// Give each of the `fields` that uses a shared property what is common to every type, whatever the form sent: only
    /// `actions::shared_properties` changes it. `existing` are the type's properties: one that is shared stays so, even
    /// when the form dates from before. A form can't bring back one that is no longer shared.
    pub async fn fill(fields: &mut [PropertyFields], existing: &[ItemTypeProperty]) -> laravel::Result<()> {
        let mut ids = Vec::new();
        for (index, field) in fields.iter_mut().enumerate() {
            if let Some(property) = existing.iter().find(|property| Some(property.id) == field.id) {
                if field.shared_property_id.is_some() && property.shared_property_id.is_none() {
                    invalid!(format!("properties.{index}.shared_property_id") => "errors.property_not_shared");
                }
                field.shared_property_id = property.shared_property_id;
            }
            ids.extend(field.shared_property_id);
        }
        if ids.is_empty() {
            return Ok(());
        }

        let shared = Self::query().filter(Self::id.is_in(&ids)).get().await?;
        for (index, field) in fields.iter_mut().enumerate() {
            let Some(id) = field.shared_property_id else { continue };
            let Some(shared) = shared.iter().find(|shared| shared.id == id) else {
                invalid!(format!("properties.{index}.shared_property_id") => "errors.property_not_shared");
            };
            field.copy(shared);
        }

        Ok(())
    }

    /// Make a shared property of the `fields` that ask for it, which then use it.
    pub(super) async fn share(fields: &mut PropertyFields) -> laravel::Result<()> {
        if fields.share && fields.shared_property_id.is_none() {
            fields.shared_property_id = Some(create!(Self { ..&*fields }).await?.id);
        }

        Ok(())
    }
}

impl ActivityModel for SharedProperty {
    fn get_activitylog_options(&self) -> LogOptions {
        LogName::ItemTypes.options().log_only([
            "label",
            "slug",
            "kind",
            "entity_type_id",
            "multiple",
            "linked_item_types",
            "two_way",
            "other_label",
            "link_value",
            "rules",
            "filterable",
            "default_filter",
            "sortable",
        ])
    }

    fn before_activity_logged(&self, activity: &mut ActivityDraft, _event: &str) -> spatie_activitylog::Result<()> {
        activity.properties.insert("name".into(), self.label.clone().into());

        Ok(())
    }
}

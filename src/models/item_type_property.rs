use laravel::db::Builder;
use laravel::model::{HasMany, create, model, update};
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::time::Timestamp;
use spatie_activitylog::{ActivityDraft, ActivityModel, LogOptions, Model, ModelRef};

use crate::models::link::names_entity_type;
use crate::models::records::{self, Records};
use crate::models::{
    Item, ItemType, LinkValue, LinkedItemTypes, LogName, NumberFilter, PropertyFields, PropertyKind, PropertyRules,
    SharedProperty, TypeProperty,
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
            linked_item_types: &fields.linked_item_types,
            two_way: fields.two_way,
            other_label: &fields.other_label,
            link_value: &fields.link_value,
            rules: &fields.rules,
            filterable: fields.is_filterable(),
            default_filter: fields.default_filter,
            sortable: fields.sortable,
            position,
        })
        .await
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

    fn filterable(&self) -> bool {
        self.filterable
    }

    fn sortable(&self) -> bool {
        self.sortable
    }

    fn entity_type(&self) -> Option<Ulid> {
        self.entity_type_id
    }

    fn multiple(&self) -> bool {
        self.multiple
    }

    fn link_value(&self) -> Option<&LinkValue> {
        self.link_value.as_ref()
    }

    fn owner(&self) -> Ulid {
        self.item_type_id
    }

    fn links_to_own_type(&self) -> bool {
        // No header nor sort title has the items that it links to.
        false
    }

    fn can_link_to_items() -> bool {
        true
    }

    fn linked_item_types(&self) -> Option<&LinkedItemTypes> {
        self.linked_item_types.as_ref()
    }

    fn two_way(&self) -> bool {
        self.two_way
    }

    fn other_label(&self) -> Option<&str> {
        self.other_label.as_deref()
    }

    fn records() -> &'static Records {
        &records::ITEMS
    }

    async fn load_lost_values(&mut self) -> laravel::Result<()> {
        let has_values = match self.kind {
            PropertyKind::Gallery => records::ITEMS.has_value(self.id),
            _ => records::ITEMS.has_link_values(self.id),
        };

        self.load_count(Self::items.query(|items| items.filter(has_values)))
            .await
    }

    fn lost_values(&self) -> u64 {
        self.items.count()
    }

    async fn add(owner: Ulid, id: Ulid, mut fields: PropertyFields, position: i32) -> laravel::Result<()> {
        SharedProperty::share(&mut fields).await?;
        create!(Self {
            id,
            item_type_id: owner,
            shared_property_id: fields.shared_property_id,
            filterable: fields.is_filterable(),
            label: fields.label,
            slug: fields.slug,
            kind: fields.kind,
            required: fields.required,
            entity_type_id: fields.entity_type_id,
            multiple: fields.multiple,
            linked_item_types: fields.linked_item_types,
            two_way: fields.two_way,
            other_label: fields.other_label,
            link_value: fields.link_value,
            rules: fields.rules,
            default_filter: fields.default_filter,
            sortable: fields.sortable,
            position,
        })
        .await?;

        Ok(())
    }

    async fn change(&mut self, mut fields: PropertyFields, position: i32) -> laravel::Result<()> {
        SharedProperty::share(&mut fields).await?;

        self.save_fields(&fields, fields.required, position).await
    }

    async fn remove(self) -> laravel::Result<()> {
        self.delete().await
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

    // The log names the property even once it's gone, and its type while the type exists. When a change deletes the
    // values associated with its entities, or a deletion the images of a gallery, `ItemType::save_properties` counts
    // the items that lose them; a loaded count serializes as `items_count`. A type that starts or stops using a shared
    // property is what the entry is about.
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

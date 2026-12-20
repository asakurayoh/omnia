use laravel::model::model;
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// What a property holds, which decides the field that will edit it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PropertyKind {
    Text,
    LongText,
    Number,
    Boolean,
}

/// One field of the items of a type, like the amount of an invoice.
#[model]
pub struct ItemTypeProperty {
    pub id: Ulid,
    #[serde(skip)]
    pub item_type_id: Ulid,
    pub label: String,
    pub slug: String,
    pub kind: PropertyKind,
    pub required: bool,
    #[serde(skip)]
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

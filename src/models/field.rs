use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Something that people fill in about an item. Where it comes in the form is in its `FieldPlace`.
#[model]
pub struct Field {
    pub id: Ulid,
    /// The type that it belongs to, and that it is deleted with.
    pub item_type_id: Ulid,
    pub name: String,
    pub address: String,
    pub kind: FieldKind,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum FieldKind {
    /// One line.
    Text,
}

/// The place of a field in an item type.
#[model]
pub struct FieldPlace {
    pub id: Ulid,
    pub item_type_id: Ulid,
    pub field_id: Ulid,
    pub position: i32,
    pub required: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub field: BelongsTo<Field>,
}

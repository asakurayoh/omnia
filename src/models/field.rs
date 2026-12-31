use laravel::db;
use laravel::model::{BelongsTo, HasMany, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::ItemType;

/// Something that people fill in about an item. Where it comes in the form is in its `FieldPlace`.
#[model]
pub struct Field {
    pub id: Ulid,
    /// The type that it belongs to, and that it is deleted with. A shared field has none.
    pub item_type_id: Option<Ulid>,
    pub name: String,
    /// Unique in each type that uses the field.
    pub address: String,
    /// It never changes: the values of the items depend on it.
    pub kind: FieldKind,
    pub help: Option<String>,
    #[embed(prefix = "")]
    pub settings: Settings,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub places: HasMany<FieldPlace>,
}

impl Field {
    pub fn is_shared(&self) -> bool {
        self.item_type_id.is_none()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum FieldKind {
    /// One line.
    Text,
    /// Several lines, without formatting.
    LongText,
    Number,
    Year,
    /// A day, a month and a year.
    Date,
    Duration,
    Link,
    YesNo,
}

impl FieldKind {
    /// The most characters that a value can have, for a kind that limits them.
    pub fn longest(self) -> Option<i32> {
        match self {
            Self::Text => Some(255),
            Self::LongText => Some(10_000),
            _ => None,
        }
    }

    /// "No" is an answer, so there is nothing to require.
    pub fn can_be_required(self) -> bool {
        self != Self::YesNo
    }
}

/// What a manager chooses about the values of a field. Each kind has its own settings, and leaves the others empty.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, db::Embed)]
pub struct Settings {
    /// Without one, `FieldKind::longest` is the limit.
    pub max_length: Option<i32>,
    pub format: Option<TextFormat>,
    pub decimals: Option<i16>,
    pub minimum: Option<Decimal>,
    pub maximum: Option<Decimal>,
    /// Whether a value can have several links.
    pub several: Option<bool>,
}

impl Settings {
    /// Only the settings that this kind has.
    pub fn of_kind(self, kind: FieldKind) -> Self {
        match kind {
            FieldKind::Text => Self {
                max_length: self.max_length,
                format: self.format,
                ..Self::default()
            },
            FieldKind::LongText => Self {
                max_length: self.max_length,
                ..Self::default()
            },
            FieldKind::Number => Self {
                decimals: self.decimals.or(Some(0)),
                minimum: self.minimum,
                maximum: self.maximum,
                ..Self::default()
            },
            FieldKind::Link => Self {
                several: self.several.or(Some(false)),
                ..Self::default()
            },
            FieldKind::Year | FieldKind::Date | FieldKind::Duration | FieldKind::YesNo => Self::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TextFormat {
    Isbn,
    Barcode,
    Email,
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
    pub item_type: BelongsTo<ItemType>,
    #[belongs_to]
    pub field: BelongsTo<Field>,
}

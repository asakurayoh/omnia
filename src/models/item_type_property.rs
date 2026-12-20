use laravel::model::model;
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use spatie_activitylog::{ActivityDraft, ActivityModel, LogOptions};

use crate::models::LogName;

/// What a property holds, which decides the field that will edit it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PropertyKind {
    Text,
    LongText,
    Number,
    Boolean,
}

impl PropertyKind {
    /// Whether a property of this kind may be in a type's header, in a title or a subtitle. A new kind decides it.
    pub fn fits_header(self) -> bool {
        match self {
            Self::Text | Self::Number => true,
            Self::LongText | Self::Boolean => false,
        }
    }

    /// Whether `value`, not empty, fits a property of this kind; the error is a translation key. A text holds at most
    /// 255 characters, a long text has no limit, a number is a whole number, and a yes/no is `true` or `false`. A
    /// new kind decides its own.
    pub fn check(self, value: &Value) -> Result<(), &'static str> {
        match (self, value) {
            (Self::Text, Value::String(text)) if text.chars().count() > TEXT_LENGTH => Err("errors.too_long"),
            (Self::Text | Self::LongText, Value::String(_)) => Ok(()),
            (Self::Number, Value::Number(number)) if number.is_i64() => Ok(()),
            (Self::Number, Value::Number(_)) => Err("errors.whole_number"),
            (Self::Boolean, Value::Bool(_)) => Ok(()),
            (Self::Text | Self::LongText | Self::Number | Self::Boolean, _) => Err("errors.invalid"),
        }
    }
}

/// The most characters of a text value.
const TEXT_LENGTH: usize = 255;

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
    #[serde(skip)]
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl ActivityModel for ItemTypeProperty {
    fn get_activitylog_options(&self) -> LogOptions {
        LogName::ItemTypes
            .options()
            .log_only(["label", "slug", "kind", "required"])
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

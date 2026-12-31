use laravel::model::{HasMany, model};
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::FieldPlace;

/// What a space collects, like its books. Its managers describe it.
#[model]
pub struct ItemType {
    pub id: Ulid,
    pub plural_name: String,
    pub singular_name: String,
    /// Unique in the space. It always follows a fixed word in a path, so it can be any word.
    pub address: String,
    /// The gender of the names, which only a space in French asks for. Without one, they are masculine.
    pub gender: Option<Gender>,
    /// The name of one of `support::icons`.
    pub icon: String,
    /// Its place in the list. Numbers can be missing, but two types never have the same.
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub places: HasMany<FieldPlace>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Gender {
    Masculine,
    Feminine,
}

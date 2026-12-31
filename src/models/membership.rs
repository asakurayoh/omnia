use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

/// What someone may do in a space.
///
/// PostgreSQL doesn't protect this table, since it is read before a space is open: go through `actions::memberships`.
#[model(connection = "postgres")]
pub struct Membership {
    pub id: u64,
    pub space_id: Ulid,
    pub user_id: u64,
    pub role: Role,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Also manages the settings and the members.
    Manager,
    /// Also manages the items.
    Member,
    /// Sees the whole space.
    Reader,
}

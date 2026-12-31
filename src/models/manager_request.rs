use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Role, User};

/// A manager asked to remove another one from a space, or to give them a lower role.
///
/// The closed ones stay, so that the link of the email can say that the request is over.
///
/// PostgreSQL doesn't protect this table: go through `actions::memberships::manager_requests`.
#[model(connection = "postgres")]
pub struct ManagerRequest {
    pub id: Ulid,
    pub space_id: Ulid,
    /// The manager it is about.
    pub user_id: u64,
    pub asker_id: u64,
    pub change: ManagerChange,
    /// Until when the person can answer.
    pub expires_at: Timestamp,
    pub refused_at: Option<Timestamp>,
    /// When the request was accepted, cancelled or decided, or when one of the two stopped being a manager.
    pub closed_at: Option<Timestamp>,
    pub created_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub asker: BelongsTo<User>,
}

/// What happens to the manager once the request is accepted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ManagerChange {
    Member,
    Reader,
    Removal,
}

impl ManagerChange {
    /// The role that the person gets, unless they are removed.
    pub fn role(self) -> Option<Role> {
        match self {
            Self::Member => Some(Role::Member),
            Self::Reader => Some(Role::Reader),
            Self::Removal => None,
        }
    }
}

impl ManagerRequest {
    /// After a refusal or 7 days, only a superadmin can answer.
    pub fn waits_for_superadmin(&self) -> bool {
        self.refused_at.is_some() || self.expires_at <= laravel::now().timestamp()
    }
}

use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

use crate::models::Role;

/// Someone was asked by email to join a space. Each sending is a new invitation, which closes the previous one.
///
/// PostgreSQL doesn't protect this table: go through `actions::memberships::invitations`.
#[model(connection = "postgres")]
pub struct Invitation {
    pub id: Ulid,
    pub space_id: Ulid,
    /// In lowercase.
    pub email: String,
    pub role: Role,
    pub invited_by: Option<u64>,
    /// Missing until the job creates the link.
    #[serde(skip)]
    pub token_hash: Option<String>,
    pub expires_at: Timestamp,
    /// When the invitation was accepted, cancelled or replaced.
    pub closed_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

impl Invitation {
    pub fn is_expired(&self) -> bool {
        self.expires_at <= laravel::now().timestamp()
    }
}

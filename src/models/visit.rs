use laravel::model::{BelongsTo, model};
use laravel::str::Ulid;
use laravel::time::Timestamp;

use crate::models::User;

/// A superadmin in a space, with the rights of a manager. Each has one at most.
///
/// The row goes away when the visit ends, or once the visitor was told that its hour passed.
///
/// PostgreSQL doesn't protect this table: go through `actions::visits`.
#[model(connection = "postgres")]
pub struct Visit {
    pub id: u64,
    pub user_id: u64,
    pub space_id: Ulid,
    pub expires_at: Timestamp,
    /// When it ended by itself, once the journal of the space says so.
    pub ended_at: Option<Timestamp>,
    pub created_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl Visit {
    pub fn is_over(&self) -> bool {
        self.expires_at <= laravel::now().timestamp()
    }
}

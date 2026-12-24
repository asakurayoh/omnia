use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

/// A request to change a user's email. Each link's token is stored hashed, and emptied once the link no longer
/// works: used, cancelled, or replaced. The scheduler deletes the row daily, once both links expired
/// (`email_changes::prune`).
#[model]
pub struct EmailChange {
    pub id: Ulid,
    pub user_id: u64,
    /// The order of the user's requests, from 0, given under the lock on the user: unlike clock times, never equal.
    pub sequence: i32,
    /// The address the request changed from, which its reversion link puts back.
    pub old_email: String,
    pub new_email: String,
    #[serde(skip)]
    pub hashed_confirm_token: Option<String>,
    #[serde(skip)]
    pub hashed_revert_token: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

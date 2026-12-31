use laravel::db::Builder;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

/// Someone asked to sign in with another address. It waits for a confirmation from the new address, then can be undone
/// from the old one.
#[model(connection = "postgres")]
pub struct EmailChange {
    pub id: Ulid,
    pub user_id: u64,
    /// Reserved for its owner while the change can be undone.
    pub old_email: String,
    pub new_email: String,
    /// Missing until the job creates the link, and for good when the address belongs to another account.
    #[serde(skip)]
    pub confirm_token_hash: Option<String>,
    /// When the confirmation link stops working.
    pub expires_at: Timestamp,
    pub confirmed_at: Option<Timestamp>,
    #[serde(skip)]
    pub undo_token_hash: Option<String>,
    /// When the link that undoes the change stops working.
    pub undo_until: Option<Timestamp>,
    /// When the change was cancelled, replaced by a new request or undone.
    pub closed_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

impl EmailChange {
    /// The change of this account that waits for a confirmation.
    pub async fn pending_of(user_id: u64) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::user_id.eq(user_id) & Self::closed_at.is_null() & Self::confirmed_at.is_null())
            .filter(Self::expires_at.gt(laravel::now().timestamp()))
            .first()
            .await
    }

    /// Whether this address is kept for someone who can still undo a change, other than `user_id`.
    pub async fn reserves(email: &str, user_id: Option<u64>) -> laravel::Result<bool> {
        let changes = Self::query()
            .filter(Self::old_email.eq(email) & Self::closed_at.is_null())
            .filter(Self::undo_until.gt(laravel::now().timestamp()));

        match user_id {
            Some(user_id) => changes.filter(Self::user_id.ne(user_id)).exists().await,
            None => changes.exists().await,
        }
    }

    /// The changes of this account that can still be undone.
    pub fn undoable_of(user_id: u64) -> Builder<Self> {
        Self::query()
            .filter(Self::user_id.eq(user_id) & Self::closed_at.is_null())
            .filter(Self::undo_until.gt(laravel::now().timestamp()))
    }

    /// The first change that left this address and can still be undone: going back to the address undoes it.
    pub async fn that_left(email: &str, user_id: u64) -> laravel::Result<Option<Self>> {
        Self::undoable_of(user_id)
            .filter(Self::old_email.eq(email))
            .oldest(Self::confirmed_at)
            .first()
            .await
    }

    pub fn is_pending(&self) -> bool {
        self.closed_at.is_none() && self.confirmed_at.is_none() && self.expires_at > laravel::now().timestamp()
    }

    pub fn can_be_undone(&self) -> bool {
        self.closed_at.is_none() && self.undo_until.is_some_and(|until| until > laravel::now().timestamp())
    }
}

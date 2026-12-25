use laravel::auth::{Access, policy};
use laravel::db::Json;
use laravel::model::{BelongsTo, model};
use laravel::str::Ulid;
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::User;

/// An AI assistant connected to a user's account, which it uses in their name until they disconnect it. Its tokens are
/// only kept hashed (see `actions::assistants`).
#[model]
pub struct Assistant {
    pub id: Ulid,
    #[serde(skip)]
    pub user_id: u64,
    /// The address of the document that describes it.
    #[serde(skip)]
    pub client_id: String,
    /// The name it gives itself.
    pub name: String,
    /// Whether it can add and edit, and not only read.
    pub can_write: bool,
    #[serde(skip)]
    pub hashed_access_token: String,
    #[serde(skip)]
    pub access_token_expires_at: Timestamp,
    /// The part that every refresh token of the connection has: it finds the connection of one already used.
    #[serde(skip)]
    pub hashed_refresh_family: String,
    #[serde(skip)]
    pub hashed_refresh_token: String,
    /// Within a minute.
    pub last_used_at: Timestamp,
    pub created_at: Timestamp,
    #[serde(skip)]
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

/// What a user approved, until the assistant exchanges its code for tokens.
#[model]
pub struct AssistantCode {
    pub id: Ulid,
    pub user_id: u64,
    #[serde(skip)]
    pub hashed_code: String,
    pub client_id: String,
    pub client_name: String,
    /// Where the code was sent.
    pub redirect_uri: String,
    /// The hash of the secret that only the assistant that asked for the code knows (PKCE).
    pub code_challenge: String,
    pub resource: String,
    pub can_write: bool,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Changes that an assistant prepared, and that it can confirm once, until they expire. Their images wait in a folder of
/// their own (see `actions::assistant_reviews`).
#[model]
pub struct AssistantReview {
    pub id: Ulid,
    pub assistant_id: Ulid,
    pub changes: Json<Value>,
    /// What tells whether the items and the types they were checked against changed since.
    pub versions: Json<Value>,
    /// What its user approves.
    pub text: String,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// A user sees and disconnects only their own assistants.
pub struct AssistantPolicy;

#[policy]
impl AssistantPolicy {
    /// Someone else's answers as if it didn't exist.
    pub fn disconnect(user: &User, assistant: &Assistant) -> Access {
        if assistant.user_id == user.id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

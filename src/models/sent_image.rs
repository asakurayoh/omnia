use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

use crate::models::Image;

/// An image that a user sent for a gallery, until they save the item or the entity that has it: only they can put it in
/// one. `actions::galleries::prune` deletes what is never saved.
#[model]
pub struct SentImage {
    /// That of the image.
    pub id: Ulid,
    /// `None` once the user is gone: nobody can take it anymore.
    #[serde(skip)]
    pub user_id: Option<u64>,
    #[serde(skip)]
    pub image: Image,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

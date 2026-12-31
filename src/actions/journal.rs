//! What people did in a space.

use laravel::model::create;
use serde_json::Value;
use tenancy::prelude::*;

use crate::models::{JournalEntry, Space, User};

/// Write what `user` did in the journal of the space.
///
/// Commit the change first: a space has its own connection, which doesn't see an open transaction.
pub async fn record(space: &Space, user: &User, action: &str, details: Value) -> laravel::Result<()> {
    space
        .run(async {
            create!(JournalEntry {
                user_id: user.id,
                user_name: &user.name,
                action: action,
                details: details
            })
            .await
            .map(drop)
        })
        .await
}

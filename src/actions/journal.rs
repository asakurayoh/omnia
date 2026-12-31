//! What people did in a space.

use laravel::model::create;
use serde_json::Value;
use tenancy::prelude::*;

use crate::models::{JournalEntry, Space, User};

/// Write what `user` did in the journal of the space.
///
/// Commit the change first: a space has its own connection, which doesn't see an open transaction. An error is only
/// reported, since the change itself is done: people who try again would find it already there.
pub async fn record(space: &Space, user: &User, action: &str, details: Value) {
    let recorded = space
        .run(async {
            create!(JournalEntry {
                user_id: user.id,
                user_name: &user.name,
                action: action,
                details: details
            })
            .await
        })
        .await;

    if let Err(error) = recorded {
        laravel::report(error);
    }
}

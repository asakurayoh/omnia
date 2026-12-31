//! What people did in a space.

use laravel::model::create;
use laravel::time::Timestamp;
use serde_json::{Map, Value, json};
use tenancy::prelude::*;

use crate::actions::visits;
use crate::models::{JournalEntry, Space, User};

/// Write what `user` did in the journal of the space.
///
/// Commit the change first: a space has its own connection, which doesn't see an open transaction. An error is only
/// reported, since the change itself is done: people who try again would find it already there.
///
/// The entry is marked by itself when a visitor makes the request.
pub async fn record(space: &Space, user: &User, action: &str, details: Value) {
    // The entries keep the order in which they are written. A request that the hour caught halfway comes after the end
    // of its visit, but keeps its mark...
    if let Err(error) = visits::end_overdue(space).await {
        laravel::report(error);
    }

    let now = laravel::now().timestamp();
    write(space, user, action, details, visits::is_under_way(), now).await;
}

/// Write an entry about a moment that may have passed. Only the end of a visit and the demo data need it.
pub async fn write(space: &Space, user: &User, action: &str, details: Value, during_visit: bool, at: Timestamp) {
    let recorded = space
        .run(async {
            create!(JournalEntry {
                user_id: user.id,
                user_name: &user.name,
                action: action,
                details: details,
                during_visit: during_visit,
                created_at: at
            })
            .await
        })
        .await;

    if let Err(error) = recorded {
        laravel::report(error);
    }
}

/// The details of a change: what differs, with the value before and after.
pub fn changes<'a>(fields: impl IntoIterator<Item = (&'a str, Value, Value)>) -> Map<String, Value> {
    fields
        .into_iter()
        .filter(|(_, from, to)| from != to)
        .map(|(field, from, to)| (field.to_owned(), json!({ "from": from, "to": to })))
        .collect()
}

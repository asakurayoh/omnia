use laravel::db::{self, Connection};

use crate::spaces;

/// Until the end of the transaction on the `postgres` connection, whoever else holds this key waits.
pub async fn hold(key: &str) -> laravel::Result<()> {
    hold_on(&db::connection("postgres")?, key).await
}

/// The same for a key of the current space, until the end of the transaction on its own connection.
///
/// # Panics
///
/// Panics outside a space.
pub async fn hold_in_space(key: &str) -> laravel::Result<()> {
    hold_on(&db::default_connection()?, &spaces::cache_key(key)).await
}

async fn hold_on(connection: &Connection, key: &str) -> laravel::Result<()> {
    db::query!(connection, "SELECT pg_advisory_xact_lock(hashtextextended({key}, 0))")
        .statement()
        .await
        .map(drop)
}

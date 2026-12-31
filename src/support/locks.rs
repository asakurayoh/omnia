use laravel::db;

/// Until the end of the transaction on the `postgres` connection, whoever else holds this key waits.
pub async fn hold(key: &str) -> laravel::Result<()> {
    let connection = db::connection("postgres")?;

    db::query!(&connection, "SELECT pg_advisory_xact_lock(hashtextextended({key}, 0))")
        .statement()
        .await
        .map(drop)
}

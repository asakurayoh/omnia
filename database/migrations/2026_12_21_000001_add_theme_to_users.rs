use laravel::db::Transaction;

/// The light or dark theme each user chose, so it follows them on every device. Everyone starts on the device's own.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("theme").default("system");
        })
        .await
}

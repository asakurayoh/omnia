use laravel::db::Transaction;

/// The image of an item; its files are on the default disk.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("items", |table| {
            table.jsonb("image").nullable();
        })
        .await
}

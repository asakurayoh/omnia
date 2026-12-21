use laravel::db::Transaction;

/// Which properties an item's card shows under its header, and where. Nullable and without a backfill: a type without a
/// layout shows nothing under its header until an administrator sets one.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("item_types", |table| {
            table.jsonb("layout").nullable();
        })
        .await
}

use laravel::db::Transaction;

/// How the items of a type present themselves: their title and subtitle templates. No default and no backfill: every
/// type gets its header when it's created, and there is no production data, so a database that already has item
/// types is reset with `migrate:fresh`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("item_types", |table| {
            table.jsonb("header");
        })
        .await
}

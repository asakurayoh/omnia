use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("isbn_ranges", |table| {
            table.id();
            table.jsonb("ranges");
            table.timestamp("published_at");
            table.timestamps();
        })
        .await
}

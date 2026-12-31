use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("spaces", |table| {
            table.timestamp("erase_at").nullable();
        })
        .await
}

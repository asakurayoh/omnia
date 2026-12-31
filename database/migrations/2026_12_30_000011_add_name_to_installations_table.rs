use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("installations", |table| {
            table.string("name").default("Omnia");
        })
        .await
}

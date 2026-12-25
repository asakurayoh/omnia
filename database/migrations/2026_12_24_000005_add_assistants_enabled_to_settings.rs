use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("settings", |table| {
            table.boolean("assistants_enabled").default(false);
        })
        .await
}

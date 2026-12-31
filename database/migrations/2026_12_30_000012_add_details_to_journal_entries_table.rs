use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("journal_entries", |table| {
            // As the person was called at that time...
            table.string("user_name").nullable();
            table.jsonb("details").default("{}");
        })
        .await
}

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("journal_entries", |table| {
            // The order of the journal of a space...
            table.index(["tenant_id", "created_at", "id"]);
        })
        .await
}

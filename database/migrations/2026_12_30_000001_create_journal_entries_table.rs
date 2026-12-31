use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("journal_entries", |table| {
            table.ulid("id").primary();
            // No foreign key: the journal still tells who did it once the account is gone...
            table.foreign_id("user_id").nullable();
            table.string("action");
            table.boolean("during_visit").default(false);
            table.timestamp("created_at");
        })
        .await?;

    tenancy::rows::belongs_to_tenant(tx, "journal_entries").await
}

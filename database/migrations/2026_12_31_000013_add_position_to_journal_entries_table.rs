use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // PostgreSQL numbers the entries as they come, since two of the same instant have random IDs. Those already there get
    // theirs in the order of the table, which is close enough: no installation has real data yet...
    tx.query("ALTER TABLE journal_entries ADD COLUMN position bigint GENERATED ALWAYS AS IDENTITY")
        .statement()
        .await?;

    tx.schema()
        .alter("journal_entries", |table| {
            table.drop_index("journal_entries_tenant_id_created_at_id_index");
            // The order of the journal of a space...
            table.index(["tenant_id", "position"]);
        })
        .await
}

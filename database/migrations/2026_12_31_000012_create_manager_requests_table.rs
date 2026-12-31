use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("manager_requests", |table| {
            table.ulid("id").primary();
            table.foreign_ulid("space_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("asker_id").references("users").cascade_on_delete();
            table.string("change");
            table.timestamp("expires_at");
            table.timestamp("refused_at").nullable();
            table.timestamp("closed_at").nullable();
            table.timestamp("created_at");
            table.index(["space_id", "user_id", "created_at"]);
        })
        .await?;

    tx.query(
        "ALTER TABLE manager_requests \
         ADD CONSTRAINT manager_requests_change_check CHECK (change IN ('member', 'reader', 'removal'))",
    )
    .statement()
    .await?;

    // One request at a time per person and space...
    tx.query(
        "CREATE UNIQUE INDEX manager_requests_open_unique ON manager_requests (space_id, user_id) \
         WHERE closed_at IS NULL",
    )
    .statement()
    .await
    .map(drop)
}

use laravel::db::Transaction;

/// The changes that an assistant prepared, until their user approves them.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("assistant_reviews", |table| {
            table.ulid("id").primary();
            table.foreign_ulid("assistant_id").constrained().cascade_on_delete();
            table.jsonb("changes");
            table.jsonb("versions");
            table.text("text");
            table.timestamp("expires_at").index();
            table.timestamps();

            table.index("assistant_id");
        })
        .await
}

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("email_changes", |table| {
            table.ulid("id").primary();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("old_email");
            table.string("new_email");
            table.string("confirm_token_hash").nullable().unique();
            table.timestamp("expires_at");
            table.timestamp("confirmed_at").nullable();
            table.string("undo_token_hash").nullable().unique();
            table.timestamp("undo_until").nullable();
            table.timestamp("closed_at").nullable();
            table.timestamp("created_at").index();
            table.index(["user_id", "created_at"]);
            table.index(["old_email"]);
        })
        .await
}

use laravel::db::Transaction;

/// The AI assistants connected to a user's account.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("assistants", |table| {
            table.ulid("id").primary();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.text("client_id");
            table.string("name");
            table.boolean("can_write").default(false);
            table.string("hashed_access_token").unique();
            table.timestamp("access_token_expires_at");
            table.string("hashed_refresh_family").unique();
            table.string("hashed_refresh_token");
            table.timestamp("last_used_at").index();
            table.timestamps();

            table.index("user_id");
        })
        .await
}

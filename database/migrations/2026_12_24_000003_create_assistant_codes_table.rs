use laravel::db::Transaction;

/// The codes that an approved assistant exchanges for its tokens, once.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("assistant_codes", |table| {
            table.ulid("id").primary();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("hashed_code").unique();
            table.text("client_id");
            table.string("client_name");
            table.text("redirect_uri");
            table.string("code_challenge");
            table.text("resource");
            table.boolean("can_write");
            table.timestamp("expires_at").index();
            table.timestamps();

            table.index("user_id");
        })
        .await
}

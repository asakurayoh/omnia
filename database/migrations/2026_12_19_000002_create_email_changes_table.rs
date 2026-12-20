use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("email_changes", |table| {
            table.ulid("id").primary();
            table.foreign_ulid("user_id").constrained().cascade_on_delete();
            table.integer("sequence");
            table.string("old_email");
            table.string("new_email");
            table.string("hashed_confirm_token").nullable();
            table.string("hashed_revert_token").nullable();
            table.timestamps();

            table.unique(["user_id", "sequence"]);
        })
        .await
}

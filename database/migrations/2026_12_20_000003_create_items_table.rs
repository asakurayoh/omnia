use laravel::db::Transaction;

/// The items of each user's collection. Their values are keyed by property id, so renaming a property changes nothing.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("items", |table| {
            table.ulid("id").primary();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_ulid("item_type_id").constrained().cascade_on_delete();
            table.jsonb("values");
            table.timestamps();
            table.index(["user_id", "created_at"]);
        })
        .await
}

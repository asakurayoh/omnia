use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("visits", |table| {
            table.id();
            // A superadmin visits one space at a time...
            table.foreign_id("user_id").unique().constrained().cascade_on_delete();
            table.foreign_ulid("space_id").constrained().cascade_on_delete();
            table.timestamp("expires_at");
            table.timestamp("ended_at").nullable();
            table.timestamp("created_at");
            table.index(["space_id"]);
        })
        .await
}

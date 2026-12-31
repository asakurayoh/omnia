use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("memberships", |table| {
            table.id();
            table.foreign_ulid("space_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("role");
            table.timestamps();
            table.unique(["space_id", "user_id"]);
            table.index(["user_id"]);
        })
        .await?;

    tx.query(
        "ALTER TABLE memberships \
         ADD CONSTRAINT memberships_role_check CHECK (role IN ('manager', 'member', 'reader'))",
    )
    .statement()
    .await
    .map(drop)
}

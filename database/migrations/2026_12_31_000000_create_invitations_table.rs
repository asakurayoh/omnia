use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("invitations", |table| {
            table.ulid("id").primary();
            table.foreign_ulid("space_id").constrained().cascade_on_delete();
            table.string("email");
            table.string("role");
            table
                .foreign_id("invited_by")
                .nullable()
                .references("users")
                .null_on_delete();
            table.string("token_hash").nullable().unique();
            table.timestamp("expires_at");
            table.timestamp("closed_at").nullable();
            table.timestamp("created_at");
            table.index(["space_id", "created_at"]);
        })
        .await?;

    tx.query(
        "ALTER TABLE invitations \
         ADD CONSTRAINT invitations_role_check CHECK (role IN ('manager', 'member', 'reader'))",
    )
    .statement()
    .await?;

    // An address has a single open invitation to a space...
    tx.query("CREATE UNIQUE INDEX invitations_open_unique ON invitations (space_id, email) WHERE closed_at IS NULL")
        .statement()
        .await
        .map(drop)
}

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("spaces", |table| {
            table.ulid("id").primary();
            table.string("address").unique();
            table.string("name");
            table.string("language");
            table.string("state").default("open");
            table.timestamps();
        })
        .await?;

    tx.query(
        "ALTER TABLE spaces \
         ADD CONSTRAINT spaces_address_check CHECK (address ~ '^[a-z0-9][a-z0-9-]{0,38}[a-z0-9]$'), \
         ADD CONSTRAINT spaces_language_check CHECK (language IN ('fr', 'en')), \
         ADD CONSTRAINT spaces_state_check CHECK (state IN ('open', 'closed'))",
    )
    .statement()
    .await
    .map(drop)
}

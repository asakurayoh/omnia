use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("installations", |table| {
            table.small_integer("id").primary();
            table.text("setup_token").nullable();
            table.string("language").nullable();
            table.timestamp("installed_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.query(
        "ALTER TABLE installations \
         ADD CONSTRAINT installations_id_check CHECK (id = 1), \
         ADD CONSTRAINT installations_language_check CHECK (language IN ('fr', 'en')), \
         ADD CONSTRAINT installations_installed_check CHECK (installed_at IS NULL OR language IS NOT NULL)",
    )
    .statement()
    .await?;

    // The only row: the setup locks it, so that two people can't both finish it...
    tx.query("INSERT INTO installations (id, created_at, updated_at) VALUES (1, now(), now())")
        .statement()
        .await
        .map(drop)
}

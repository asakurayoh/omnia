use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("settings", |table| {
            table.id();
            table.string("locale").default("en");
            table.text("setup_token").nullable();
            table.string("google_client_id").nullable();
            table.text("google_client_secret").nullable();
            table.string("google_domain").nullable();
            table.timestamps();
        })
        .await
}

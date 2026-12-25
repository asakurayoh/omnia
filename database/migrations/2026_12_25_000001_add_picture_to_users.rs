use laravel::db::Transaction;

/// The picture each user chose for the button of the account menu. Everyone starts with the user icon, so that nothing
/// about them goes to Gravatar until they choose it. The files of their image are on the default disk.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("picture").default("icon");
            table.jsonb("image").nullable();
            table.jsonb("image_crop").nullable();
        })
        .await
}

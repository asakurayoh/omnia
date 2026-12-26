use laravel::db::Transaction;

/// The images sent for a gallery that no item nor entity has yet. See `docs/images.md#galleries`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("sent_images", |table| {
            // That of the image, which names its folder.
            table.ulid("id").primary();
            // Kept without its user, so that its files are still deleted with it.
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.jsonb("image");
            table.timestamps();

            table.index("user_id");
            table.index("created_at");
        })
        .await
}

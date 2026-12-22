use laravel::db::Transaction;

/// The image of an entity, whose files are on the default disk, and whether the entities of a type can have one.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("entity_types", |table| {
            table.boolean("allows_image").default(false);
        })
        .await?;

    tx.schema()
        .alter("entities", |table| {
            table.jsonb("image").nullable();
        })
        .await
}

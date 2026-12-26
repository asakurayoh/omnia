use laravel::db::Transaction;

/// The sets of filters that each user named, for the list of an item type or of an entity type. See
/// `docs/items.md#views`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("saved_views", |table| {
            table.ulid("id").primary();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_ulid("item_type_id").nullable().constrained().cascade_on_delete();
            table.foreign_ulid("entity_type_id").nullable().constrained().cascade_on_delete();
            table.string("name");
            table.jsonb("filters");
            table.timestamps();
        })
        .await?;

    for statement in [
        "ALTER TABLE saved_views ADD CONSTRAINT saved_views_one_type \
         CHECK (num_nonnulls(item_type_id, entity_type_id) = 1)",
        // Whatever the case, but accents tell two names apart. The collation lowers every letter, whatever the locale
        // of the database.
        "CREATE UNIQUE INDEX saved_views_name_unique ON saved_views \
         (user_id, item_type_id, entity_type_id, lower(name COLLATE \"und-x-icu\")) NULLS NOT DISTINCT",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}

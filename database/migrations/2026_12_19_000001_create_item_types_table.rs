use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("item_types", |table| {
            table.ulid("id").primary();
            table.string("singular");
            table.string("plural");
            table.string("gender");
            table.string("slug").unique();
            table.integer("position");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("item_type_properties", |table| {
            table.ulid("id").primary();
            table.foreign_ulid("item_type_id").constrained().cascade_on_delete();
            table.string("label");
            table.string("slug");
            table.string("kind");
            table.boolean("required");
            table.integer("position");
            table.timestamps();
        })
        .await?;

    // Checked at commit, so two properties can swap their slugs in one save.
    tx.query(
        "ALTER TABLE item_type_properties ADD CONSTRAINT item_type_properties_item_type_id_slug_unique \
         UNIQUE (item_type_id, slug) DEFERRABLE INITIALLY DEFERRED",
    )
    .statement()
    .await?;

    Ok(())
}

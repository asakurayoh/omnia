use laravel::db::Transaction;

/// The links between the items of a user, and the properties that make them. See `docs/items.md#links-to-other-items`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for table in ["item_type_properties", "shared_properties"] {
        tx.schema()
            .alter(table, |table| {
                table.jsonb("linked_item_types").nullable();
                table.boolean("two_way").default(false);
                table.string("other_label").nullable();
            })
            .await?;
    }

    tx.schema()
        .create("item_links", |table| {
            table.ulid("id").primary();
            // The property, or the shared one when it's two-way: both items then read the same row.
            table
                .foreign_ulid("item_type_property_id")
                .nullable()
                .constrained()
                .cascade_on_delete();
            table.foreign_ulid("shared_property_id").nullable().constrained().cascade_on_delete();
            table.foreign_ulid("item_id").constrained().cascade_on_delete();
            table.foreign_ulid("linked_item_id").references("items").cascade_on_delete();
            // The place of the link in the list of each item.
            table.integer("position");
            table.integer("linked_position");

            table.index(["item_id"]);
            table.index(["linked_item_id"]);
            table.index(["shared_property_id"]);
        })
        .await?;

    for statement in [
        "ALTER TABLE item_links ADD CONSTRAINT item_links_one_property \
         CHECK (num_nonnulls(item_type_property_id, shared_property_id) = 1)",
        "ALTER TABLE item_links ADD CONSTRAINT item_links_two_items CHECK (item_id <> linked_item_id)",
        "CREATE UNIQUE INDEX item_links_unique ON item_links \
         (item_type_property_id, shared_property_id, item_id, linked_item_id) NULLS NOT DISTINCT",
        // The search of the items to link to, like that of the entities.
        "ALTER TABLE items ADD COLUMN title_key text GENERATED ALWAYS AS (search_key(title)) STORED",
        "CREATE INDEX items_title_key_index ON items USING gin (title_key gin_trgm_ops)",
    ] {
        tx.query(statement).statement().await?;
    }

    // Nothing fills the titles here, as in `2026_12_24_000001_sort_lists`.

    Ok(())
}

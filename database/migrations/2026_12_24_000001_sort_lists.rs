use laravel::db::Transaction;

/// What the lists are sorted by: the titles and the subtitles of the items and the entities, the properties that an
/// administrator says are sortable, and the order that each user chose for each list. See `docs/items.md#sort-order`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for table in ["item_type_properties", "entity_type_properties", "shared_properties"] {
        tx.schema()
            .alter(table, |table| {
                table.boolean("sortable").default(false);
            })
            .await?;
    }

    tx.schema()
        .alter("items", |table| {
            table.text("title").nullable();
            table.text("subtitle").nullable();
        })
        .await?;
    tx.schema()
        .alter("entities", |table| {
            table.text("subtitle").nullable();
        })
        .await?;

    tx.schema()
        .create("list_preferences", |table| {
            table.ulid("id").primary();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_ulid("item_type_id").nullable().constrained().cascade_on_delete();
            table.foreign_ulid("entity_type_id").nullable().constrained().cascade_on_delete();
            table.string("sort");
            table.string("direction").length(4);
            table.timestamps();
        })
        .await?;

    for statement in [
        // The list of every item has neither type: it's still only one row.
        "CREATE UNIQUE INDEX list_preferences_list_unique \
         ON list_preferences (user_id, item_type_id, entity_type_id) NULLS NOT DISTINCT",
        // Without the subtitles: with a title, one could be too long for an index entry.
        "DROP INDEX entities_entity_type_id_title_id_index",
        "CREATE INDEX entities_entity_type_id_title_index \
         ON entities (entity_type_id, title COLLATE ignore_case_accents)",
        "CREATE INDEX items_user_id_title_index ON items (user_id, title COLLATE ignore_case_accents)",
        "CREATE INDEX items_user_id_item_type_id_title_index \
         ON items (user_id, item_type_id, title COLLATE ignore_case_accents)",
    ] {
        tx.query(statement).statement().await?;
    }

    // Nothing fills the titles here: `Titles` reads the types as the models have them now, with columns that a later
    // migration adds. The last migration that adds some fills them, for an installation that comes from before too.

    Ok(())
}

use laravel::db::Transaction;

/// The entities of each type, shared by every user. Their values are keyed by property id, like an item's, and their
/// title is the one their type's header gives them, kept to sort them and to find duplicates.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Compares titles ignoring case and accents. `migrate:fresh` drops the tables but not the collations.
    tx.query(
        "CREATE COLLATION IF NOT EXISTS ignore_case_accents \
         (provider = icu, locale = 'und-u-ks-level1', deterministic = false)",
    )
    .statement()
    .await?;

    tx.schema()
        .create("entities", |table| {
            table.ulid("id").primary();
            table.foreign_ulid("entity_type_id").constrained().cascade_on_delete();
            table.jsonb("values");
            table.text("title").nullable().collation("und-x-icu");
            table.timestamps();
            table.index(["entity_type_id", "title", "id"]);
        })
        .await
}

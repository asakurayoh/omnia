use laravel::db::{self, Transaction};

use crate::models::Titles;

/// What the lists compare in the order of titles: each item and each entity has it as one text, made of the title and
/// the subtitle of its header, or of the properties that an administrator chose for its type. See
/// `docs/items.md#sort-title`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // As `ignore_case_accents`, and with the numbers in order. `migrate:fresh` drops the tables but not the collations.
    tx.query(
        "CREATE COLLATION IF NOT EXISTS natural_order \
         (provider = icu, locale = 'und-u-kn-ks-level1', deterministic = false)",
    )
    .statement()
    .await?;

    for table in ["item_types", "entity_types"] {
        tx.schema()
            .alter(table, |table| {
                table.jsonb("sort_title").nullable();
            })
            .await?;
    }
    for table in ["items", "entities"] {
        tx.schema()
            .alter(table, |table| {
                table.drop_column("subtitle");
                table.text("sort_title").nullable().collation("natural_order");
            })
            .await?;
    }

    // The lists no longer compare the titles.
    for statement in [
        "DROP INDEX entities_entity_type_id_title_index",
        "DROP INDEX items_user_id_title_index",
        "DROP INDEX items_user_id_item_type_id_title_index",
    ] {
        tx.query(statement).statement().await?;
    }

    // Only the application knows what a type makes. A new installation has nothing to fill.
    if db::table("items").exists().await? || db::table("entities").exists().await? {
        Titles::lock().await?.refresh_all().await?;
    }

    // Once filled, which makes them faster.
    for statement in [
        "CREATE INDEX entities_entity_type_id_sort_title_index ON entities (entity_type_id, sort_title)",
        "CREATE INDEX items_user_id_sort_title_index ON items (user_id, sort_title)",
        "CREATE INDEX items_user_id_item_type_id_sort_title_index ON items (user_id, item_type_id, sort_title)",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}

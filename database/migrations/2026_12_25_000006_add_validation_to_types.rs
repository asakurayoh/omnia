use laravel::db::{self, Transaction};

use crate::models::Titles;

/// What the properties of a type require of each other. See `docs/item-types.md#validation-rules`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for table in ["item_types", "entity_types"] {
        tx.schema()
            .alter(table, |table| {
                table.jsonb("validation").nullable();
            })
            .await?;
    }

    // The titles and the sort titles of the migrations before: only the application knows what a type makes, and it
    // reads the types with this column. A new installation has nothing to fill.
    if db::table("items").exists().await? || db::table("entities").exists().await? {
        Titles::lock().await?.refresh_all().await?;
    }

    Ok(())
}

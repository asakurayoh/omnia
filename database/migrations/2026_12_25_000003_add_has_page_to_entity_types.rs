use laravel::db::{self, Transaction};

use crate::models::Titles;

/// Whether the entities of a type each have a page. See `docs/entity-types.md#a-dedicated-page`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("entity_types", |table| {
            table.boolean("has_page").default(false);
        })
        .await?;

    // The titles and the sort titles of the migrations before: only the application knows what a type makes, and it reads
    // the types with this column. A new installation has nothing to fill.
    if db::table("items").exists().await? || db::table("entities").exists().await? {
        Titles::lock().await?.refresh_all().await?;
    }

    Ok(())
}

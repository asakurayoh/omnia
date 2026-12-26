use laravel::db::Transaction;

/// Whether the entities of a type each have a page. See `docs/entity-types.md#a-dedicated-page`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("entity_types", |table| {
            table.boolean("has_page").default(false);
        })
        .await?;

    // Nothing fills the titles here, as in `2026_12_24_000001_sort_lists`.

    Ok(())
}

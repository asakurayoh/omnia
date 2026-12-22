use laravel::db::Transaction;

/// What the values of a property must respect, like a format or limits. Nullable and without a backfill: the existing
/// properties have no rules.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for table in ["item_type_properties", "entity_type_properties"] {
        tx.schema()
            .alter(table, |table| {
                table.jsonb("rules").nullable();
            })
            .await?;
    }

    Ok(())
}

use laravel::db::{self, Transaction, col, values};

/// Whether the lists have a filter for a property. Those that exist take the default of their kind: long texts lose the
/// filter they had, and web addresses never had one.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for table in ["item_type_properties", "entity_type_properties", "shared_properties"] {
        tx.schema()
            .alter(table, |table| {
                table.boolean("filterable").default(true);
            })
            .await?;
        db::table(table)
            .filter(col("kind").is_in(["long_text", "url"]))
            .update(values! { filterable: false })
            .await?;
    }

    Ok(())
}

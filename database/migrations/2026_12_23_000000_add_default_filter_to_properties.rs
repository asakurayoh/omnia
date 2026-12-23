use laravel::db::Transaction;

/// How the filter of a number starts in the lists: `exactly` one value, or `between` two. The other kinds keep the
/// default, which nothing reads.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for table in ["item_type_properties", "entity_type_properties", "shared_properties"] {
        tx.schema()
            .alter(table, |table| {
                table.string("default_filter").default("exactly");
            })
            .await?;
    }

    Ok(())
}

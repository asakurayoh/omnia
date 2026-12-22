use laravel::db::Transaction;

/// What a property associates with each of its entities, like the role of each actor in a film. Nullable and without a
/// backfill: the items keep their lists of ids, which are read as links without a value.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("item_type_properties", |table| {
            table.jsonb("link_value").nullable();
        })
        .await
}

use laravel::db::Transaction;

/// Properties that link items to the entities of a type. An item's `values` hold the ids of its entities, which the
/// index finds before an entity is deleted.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("item_type_properties", |table| {
            // No cascade: a type that a property points to can't be deleted.
            table.foreign_ulid("entity_type_id").nullable().constrained();
            table.boolean("multiple").default(false);
        })
        .await?;

    tx.schema()
        .alter("items", |table| {
            table.index("values").algorithm("gin");
        })
        .await
}

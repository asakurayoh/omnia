use laravel::db::Transaction;

/// Properties defined once, for any item type to use. The property of a type that uses one keeps its own row, whose id
/// its items, its header and its layout hold. Nullable and without a backfill: no existing property is shared.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("shared_properties", |table| {
            table.ulid("id").primary();
            table.string("label");
            table.string("slug");
            table.string("kind");
            // No cascade: a type that a property points to can't be deleted.
            table.foreign_ulid("entity_type_id").nullable().constrained();
            table.boolean("multiple").default(false);
            table.jsonb("link_value").nullable();
            table.jsonb("rules").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .alter("item_type_properties", |table| {
            // No cascade: a shared property that a type uses can't be deleted.
            table.foreign_ulid("shared_property_id").nullable().constrained();
            table.unique(["shared_property_id", "item_type_id"]);
        })
        .await
}

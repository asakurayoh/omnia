use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("field_places", |table| {
            table.ulid("id").primary();
            table.foreign_ulid("item_type_id");
            table.foreign_ulid("field_id").index();
            table.integer("position");
            table.boolean("required");
            table.timestamps();
        })
        .await?;

    tenancy::rows::belongs_to_tenant(tx, "field_places").await?;
    tenancy::rows::unique(tx, "field_places", ["item_type_id", "field_id"]).await?;
    tenancy::rows::foreign(tx, "field_places", "item_type_id")
        .on("item_types")
        .cascade_on_delete()
        .await?;
    tenancy::rows::foreign(tx, "field_places", "field_id")
        .on("fields")
        .cascade_on_delete()
        .await
}

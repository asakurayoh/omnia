use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("fields", |table| {
            table.ulid("id").primary();
            table.foreign_ulid("item_type_id").index();
            table.string("name");
            table.string("address");
            table.string("kind");
            table.timestamps();
        })
        .await?;

    tenancy::rows::belongs_to_tenant(tx, "fields").await?;
    tenancy::rows::foreign(tx, "fields", "item_type_id")
        .on("item_types")
        .cascade_on_delete()
        .await
}

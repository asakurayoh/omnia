use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("fields", |table| {
            table.foreign_ulid("item_type_id").nullable().change();
        })
        .await
}

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("spaces", |table| {
            // A superadmin chose the language: the first manager who comes confirms it...
            table.boolean("language_confirmed").default(false);
        })
        .await
}

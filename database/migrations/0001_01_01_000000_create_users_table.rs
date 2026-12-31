use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("name");
            table.string("email").unique();
            table.boolean("superadmin").default(false);
            table.remember_token();
            table.timestamps();
        })
        .await?;

    tx.query("ALTER TABLE users ADD CONSTRAINT users_email_check CHECK (email = lower(email))")
        .statement()
        .await
        .map(drop)
}

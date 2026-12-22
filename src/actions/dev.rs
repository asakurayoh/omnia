//! Shortcuts of the local dev toolbar, for testing the application quickly.

use laravel::model::update;
use laravel::{cache, db};

use crate::actions::images;
use crate::models::{Setting, User};
use crate::seeders;

/// Empty every table but the migrations and the roles and permissions they create, the cache and the images. Truncating
/// keeps the schema under the running server intact; an edited migration still needs `migrate:fresh`.
pub async fn reset() -> laravel::Result<()> {
    db::query!(
        "DO $$
         DECLARE tables text;
         BEGIN
             SELECT string_agg(format('%I', tablename), ', ') INTO tables
             FROM pg_tables
             WHERE schemaname = current_schema()
                 AND tablename NOT IN ('migrations', 'roles', 'permissions', 'role_has_permissions');

             IF tables IS NOT NULL THEN
                 EXECUTE 'TRUNCATE TABLE ' || tables || ' RESTART IDENTITY CASCADE';
             END IF;
         END $$"
    )
    .unprepared()
    .await?;

    images::delete_all().await?;
    cache::flush().await
}

/// Empty the application, then fill it with the demo data, in the language it had. Returns the demo administrator.
pub async fn fill_with_demo_data() -> laravel::Result<User> {
    let locale = Setting::current().await?.locale;
    reset().await?;

    let mut settings = Setting::current().await?;
    update!(settings { locale }).await?;

    seeders::demo_data().await
}

use laravel::prelude::*;
use laravel::{cache, db};

use crate::http::handlers::dev::reveal;
use crate::models::Setting;
use crate::support::codes;

/// Empty every table but the migrations, sign everyone out and show a new setup token. Truncating keeps the schema
/// under the running server intact; an edited migration still needs `migrate:fresh`.
pub async fn store(session: Session) -> laravel::Result<Redirect> {
    db::query!(
        "DO $$
         DECLARE tables text;
         BEGIN
             SELECT string_agg(format('%I', tablename), ', ') INTO tables
             FROM pg_tables
             WHERE schemaname = current_schema() AND tablename <> 'migrations';

             IF tables IS NOT NULL THEN
                 EXECUTE 'TRUNCATE TABLE ' || tables || ' RESTART IDENTITY CASCADE';
             END IF;
         END $$"
    )
    .unprepared()
    .await?;
    cache::flush().await?;
    session.invalidate()?;

    let token = Setting::current().await?.regenerate_setup_token().await?;
    reveal("setup.token", &codes::grouped(&token))?;

    Ok(Redirect::to("/setup"))
}

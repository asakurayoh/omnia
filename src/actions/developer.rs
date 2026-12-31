//! Starting over in development. Only the routes of the `local` environment call it.

use laravel::db;
use laravel::model::create;
use laravel::storage;
use laravel::stream::TryStreamExt;

use crate::models::Installation;
use crate::seeders;

/// The disks that keep their files on this computer. Never list a shared one here: everything in it is deleted.
const LOCAL_DISKS: [&str; 2] = ["local", "public"];

/// Empty the database and delete the uploaded files, which leads back to the setup.
pub async fn start_over() -> laravel::Result<()> {
    db::connection("postgres")?
        .transaction(async |tx| {
            // Unlike `migrate:fresh`, it works while the server and the queue worker run...
            tx.query(
                "DO $$ BEGIN EXECUTE ( \
                     SELECT 'TRUNCATE ' || string_agg(quote_ident(tablename), ', ') || ' RESTART IDENTITY' \
                     FROM pg_tables WHERE schemaname = 'public' AND tablename <> 'migrations' \
                 ); END $$",
            )
            .statement()
            .await?;

            create!(Installation { id: Installation::ID }).await.map(drop)
        })
        .await?;

    for disk in LOCAL_DISKS {
        delete_files(disk).await?;
    }

    Ok(())
}

/// Start over with the data of the seeder.
pub async fn use_demo_data() -> laravel::Result<()> {
    start_over().await?;

    seeders::database().await
}

async fn delete_files(disk: &str) -> laravel::Result<()> {
    let disk = storage::disk(disk)?;
    let directories: Vec<String> = disk.directories("").try_collect().await?;
    for directory in directories {
        disk.delete_directory(&directory).await?;
    }
    let files: Vec<String> = disk.files("").try_collect().await?;
    for file in files {
        disk.delete(&file).await?;
    }

    Ok(())
}

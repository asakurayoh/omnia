//! Starting over in development. Only the routes of the `local` environment call it.

use laravel::config::database::Source;
use laravel::db;
use laravel::model::create;
use laravel::storage;
use laravel::stream::TryStreamExt;

use crate::actions::space_deletion;
use crate::models::{Installation, Space};
use crate::seeders;

/// The disks that keep their files on this computer. Never list a shared one here: everything in it is deleted.
const LOCAL_DISKS: [&str; 2] = ["local", "public"];

/// Where a database that belongs to this computer can answer. DDEV's is `db`.
const LOCAL_HOSTS: [&str; 5] = ["db", "localhost", "127.0.0.1", "[::1]", ""];

/// The name of the database, unless it is on another computer: `APP_ENV` alone doesn't prove that it can be erased.
pub fn local_database() -> Option<String> {
    let config = laravel::config();
    let connection = config.database.connections.get("postgres")?;
    // `DB_WRITE_URL` sends every transaction to another server...
    if connection.write.is_some() {
        return None;
    }
    let Source::Url(url) = &connection.source else {
        return None;
    };

    name_if_local(url).map(str::to_owned)
}

fn name_if_local(url: &str) -> Option<&str> {
    let (_, rest) = url.split_once("://")?;
    let (address, options) = rest.split_once('?').unwrap_or((rest, ""));
    let (server, name) = address.split_once('/')?;
    let host = server.rsplit_once('@').map_or(server, |(_, host)| host);
    let host = match host.rsplit_once(':') {
        Some((host, port)) if port.bytes().all(|byte| byte.is_ascii_digit()) => host,
        _ => host,
    };
    // An option can name another host or database...
    (LOCAL_HOSTS.contains(&host) && !["host", "dbname"].iter().any(|name| options.contains(name))).then_some(name)
}

/// Empty the database and delete the uploaded files, which leads back to the setup.
pub async fn start_over() -> laravel::Result<()> {
    if local_database().is_none() {
        return Err(laravel::Error::msg(
            "the database isn't on this computer, so it can't be erased",
        ));
    }

    db::connection("postgres")?
        .transaction(async |tx| {
            // The tables stay, since the server and the queue worker keep using them...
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

/// Erase a space being deleted, without waiting for its date.
pub async fn erase_now(space: Space) -> laravel::Result<()> {
    Space::query()
        .filter(Space::id.eq(space.id) & Space::erase_at.is_not_null())
        .update()
        .erase_at(laravel::now())
        .await?;

    space_deletion::erase(space).await.map(drop)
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

#[cfg(test)]
mod tests {
    use super::name_if_local;

    #[test]
    fn only_a_database_of_this_computer_can_be_erased() {
        for url in [
            "postgres://omnia:omnia@db:5432/db",
            "postgres://localhost/db",
            "postgres://a:b@[::1]:5432/db?sslmode=disable",
        ] {
            assert_eq!(name_if_local(url), Some("db"), "{url}");
        }
        for url in [
            "postgres://omnia@db.example.com:5432/db",
            "postgres://localhost@10.0.0.2/db",
            "postgres://localhost/db?host=10.0.0.2",
            "postgres://localhost/db?dbname=other",
            "db",
        ] {
            assert_eq!(name_if_local(url), None, "{url}");
        }
    }
}

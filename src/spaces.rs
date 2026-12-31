//! Where a space keeps what PostgreSQL doesn't protect: its files and its cache.

use std::path::Path;

use laravel::config::filesystems::DiskConfig;
use laravel::{context, db, storage};

use crate::models::Space;

/// The path of one of the current space's files, on any disk.
///
/// # Panics
///
/// Panics outside a space.
pub fn file_path(path: &str) -> String {
    require_space();
    tenancy::storage::path(path)
}

/// The key of one of the current space's values or locks, in the cache that every space shares.
///
/// # Panics
///
/// Panics outside a space.
pub fn cache_key(key: &str) -> String {
    require_space();
    tenancy::cache::key(key)
}

/// Name the space in every job queued from now on in this request or job, so that its erasure finds them.
///
/// Call it before you queue an email or a job about a space from outside it. Laravel encrypts what an email says, and a
/// job of a space already names it.
pub fn name_in_jobs(space: &Space) {
    context::add("space", space.id.to_string());
}

/// Delete the current space's files, on every disk.
///
/// # Panics
///
/// Panics outside a space.
pub async fn delete_files() -> laravel::Result<()> {
    let own = file_path("");
    // The folder above has the key of the space, which no other space ever gets...
    let folder = Path::new(&own)
        .parent()
        .and_then(Path::to_str)
        .filter(|folder| folder.contains('/'))
        .ok_or_else(|| laravel::Error::msg(format!("`{own}` isn't the folder of a space")))?;

    for (name, disk) in &laravel::config().filesystems.disks {
        // Laravel always declares `s3`, even when nobody set it up...
        if matches!(disk, DiskConfig::S3(s3) if s3.bucket.is_empty()) {
            continue;
        }
        storage::disk(name)?.delete_directory(folder).await?;
    }

    Ok(())
}

/// Delete the current space's values and locks from the `database` cache. Those of another store stay until they expire.
///
/// # Panics
///
/// Panics outside a space.
pub async fn clear_cache() -> laravel::Result<()> {
    let prefix = cache_key("");

    tenancy::central(async {
        db::query!("DELETE FROM cache WHERE strpos(key, {prefix}) > 0")
            .delete()
            .await?;
        db::query!("DELETE FROM cache_locks WHERE strpos(key, {prefix}) > 0")
            .delete()
            .await?;

        Ok(())
    })
    .await
}

fn require_space() {
    assert!(tenancy::key().is_some(), "no space is open");
}

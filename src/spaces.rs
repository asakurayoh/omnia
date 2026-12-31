//! Where a space keeps what PostgreSQL doesn't protect: its files and its cache.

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

fn require_space() {
    assert!(tenancy::key().is_some(), "no space is open");
}

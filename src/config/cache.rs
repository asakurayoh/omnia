use laravel::config::cache::{Cache, DatabaseStore};
use laravel::config::{self, Env};

#[config::section]
fn cache(env: &Env) -> Cache {
    let mut cache = Cache::from_env(env);

    // The queue worker reads its signals outside any space, where there is no default connection...
    let mut database = DatabaseStore::from_env(env);
    database.connection.get_or_insert("postgres".into());
    cache.add_store("database", database);

    cache
}

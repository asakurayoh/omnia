//! The page that the service worker shows when Omnia opens without a connection. Nothing else can load then, so its
//! styles, its logo and its texts are in the page itself (see `docs/deployment.md#installing-omnia`).

use std::hash::{DefaultHasher, Hash, Hasher};

use laravel::view::minijinja::{Environment, context};

use crate::models::Locale;

pub const PATH: &str = "/offline";

const VIEW: &str = include_str!("../resources/views/offline.html");
const SERVICE_WORKER: &str = include_str!("../resources/views/service-worker.js");

/// The page in `locale`. The device keeps it, so it says nothing about anyone.
pub fn page(locale: Locale) -> laravel::Result<String> {
    let (title, message, retry) = match locale {
        Locale::En => (
            "No connection",
            "Omnia needs the network to show your collection. Check your connection, then try again.",
            "Try again",
        ),
        Locale::Fr => (
            "Pas de connexion",
            "Omnia a besoin du réseau pour afficher votre collection. Vérifiez votre connexion, puis réessayez.",
            "Réessayer",
        ),
    };

    Environment::new()
        .render_named_str("offline.html", VIEW, context! { lang => locale, title, message, retry })
        .map_err(laravel::Error::from)
}

/// The script that keeps the page. It holds a hash of the page: a page that changes, with a new version or another
/// language, changes the script too, which makes the browser install it again.
pub fn service_worker(locale: Locale) -> laravel::Result<String> {
    let mut hasher = DefaultHasher::new();
    page(locale)?.hash(&mut hasher);

    Ok(SERVICE_WORKER
        .replace("__PATH__", PATH)
        .replace("__VERSION__", &format!("{:016x}", hasher.finish())))
}

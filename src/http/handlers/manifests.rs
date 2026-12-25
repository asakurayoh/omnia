use laravel::http::header::CONTENT_TYPE;
use laravel::prelude::*;
use serde_json::json;

use crate::app::NAME;
use crate::models::Setting;

/// What a browser needs to install Omnia. The backgrounds are those of the icon and of the header.
pub async fn show() -> laravel::Result<Response> {
    let manifest = json!({
        "id": "/",
        "name": NAME,
        "short_name": NAME,
        "lang": Setting::current().await?.locale,
        "start_url": "/",
        "scope": "/",
        "display": "standalone",
        "background_color": "#18181b",
        "theme_color": "#ffffff",
        "icons": [
            { "src": "/icon-192.png", "sizes": "192x192", "type": "image/png" },
            { "src": "/icon-512.png", "sizes": "512x512", "type": "image/png" },
            { "src": "/icon-maskable-512.png", "sizes": "512x512", "type": "image/png", "purpose": "maskable" },
        ],
    });

    Ok(manifest
        .to_string()
        .into_response()
        .with_header(CONTENT_TYPE, "application/manifest+json"))
}

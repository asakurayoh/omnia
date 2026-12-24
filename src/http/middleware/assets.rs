use laravel::http::header::CACHE_CONTROL;
use laravel::http::{HeaderValue, Next, middleware};
use laravel::prelude::*;

/// Where Vite puts the files whose name changes with their content.
const HASHED_ASSETS: &str = "/build/assets/";

/// Lets the browser keep the built files without asking again: a new version has new names.
#[middleware]
pub async fn keep_built_assets(request: Request, next: Next) -> laravel::Result<Response> {
    let is_hashed = request.path().starts_with(HASHED_ASSETS);
    let mut response = next.run(request).await;
    if is_hashed && response.status().is_success() {
        response.headers_mut().insert(
            CACHE_CONTROL,
            HeaderValue::from_static("public, max-age=31536000, immutable"),
        );
    }

    Ok(response)
}

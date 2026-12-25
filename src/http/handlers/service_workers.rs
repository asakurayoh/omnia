use laravel::http::header::CONTENT_TYPE;
use laravel::prelude::*;

use crate::models::Setting;
use crate::offline;

pub async fn show() -> laravel::Result<Response> {
    let script = offline::service_worker(Setting::current().await?.locale)?;

    Ok(script
        .into_response()
        .with_header(CONTENT_TYPE, "text/javascript; charset=utf-8"))
}

use laravel::view::Html;

use crate::models::Setting;
use crate::offline;

/// What the service worker keeps on the device.
pub async fn show() -> laravel::Result<Html> {
    Ok(Html::raw(offline::page(Setting::current().await?.locale)?))
}

use laravel::prelude::*;

use crate::actions::activity_log;
use crate::http::handlers::dev::explain;

/// Empty the activity log, but for the entry that says so. The toolbar's dialog confirms it on any page, signed in or
/// not, unlike a toast.
pub async fn destroy() -> laravel::Result<Redirect> {
    activity_log::clear().await?;

    explain("dev_toolbar.clear_activity_log", "dev_toolbar.activity_log_cleared")?;

    Ok(Redirect::back())
}

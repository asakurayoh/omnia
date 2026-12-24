use laravel::prelude::*;

use crate::actions::diagnostics;
use crate::diagnostics::{Language, Stage, page};
use crate::models::{SettingPolicy, User};

/// The page once setup is done. Until then, `show_diagnostics` answers instead.
pub async fn show(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Response> {
    user.authorize(SettingPolicy::update, ()).await?;

    let report = diagnostics::run(diagnostics::database().await, &request.origin()).await;

    page(&report, Stage::Installed, Language::of(&request))
}

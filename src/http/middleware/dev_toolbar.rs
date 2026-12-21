use laravel::http::{Method, Next, middleware};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::config::dev_toolbar::DevToolbar;

/// The session key of the choice to hide or show the dev toolbar's button: `"hidden"` or `"shown"`. Without it, the
/// browser decides, and hides the button only when automation drives it.
pub const CHOICE: &str = "dev_toolbar.choice";

const PARAMETER: &str = "dev_toolbar";

#[derive(Clone, Copy, Deserialize, Serialize, Enum)]
#[serde(rename_all = "snake_case")]
enum Action {
    Hide,
    Show,
}

#[laravel::query]
struct Choosing {
    dev_toolbar: Option<Action>,
}

/// `?dev_toolbar=hide` or `?dev_toolbar=show` on any page keeps the choice in the session, then goes back to the same
/// page without the parameter, so a reload or a copied link doesn't apply it again. Where the toolbar isn't enabled,
/// the parameter means nothing.
#[middleware]
pub async fn remember_dev_toolbar_choice(request: Request, next: Next) -> laravel::Result<Response> {
    if !DevToolbar::enabled(&laravel::config()) || request.method() != Method::GET {
        return Ok(next.run(request).await);
    }

    let Some(action) = request.query::<Choosing>().await?.dev_toolbar else {
        return Ok(next.run(request).await);
    };

    let choice = match action {
        Action::Hide => "hidden",
        Action::Show => "shown",
    };
    request.session()?.put(CHOICE, choice);

    Ok(Redirect::to(request.full_url_without_query([PARAMETER])).into_response())
}

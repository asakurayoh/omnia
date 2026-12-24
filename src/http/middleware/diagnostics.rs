use laravel::http::header::{ACCEPT, LOCATION};
use laravel::http::{Method, Next, middleware};
use laravel::prelude::*;

use crate::actions::{diagnostics, setup};
use crate::diagnostics::{Language, PATH, Stage, page};

/// Until setup is done, shows what is wrong with the installation instead of the setup page or of an error. It runs
/// before the cookies, the session and the check of the host, which some of these problems break.
#[middleware]
pub async fn show_diagnostics(request: Request, next: Next) -> laravel::Result<Response> {
    if !opens_a_page(&request) {
        return Ok(next.run(request).await);
    }

    let origin = request.origin();
    let language = Language::of(&request);
    let is_inertia = request.header("x-inertia").is_some();

    match request.path() {
        PATH => match unfinished(&origin).await {
            Some((report, stage)) => page(&report, stage, language),
            None => Ok(next.run(request).await),
        },
        "/setup" => match unfinished(&origin).await {
            Some((report, _)) if report.problems() > 0 => Ok(lead_to_page(language, is_inertia)),
            _ => Ok(next.run(request).await),
        },
        _ => {
            let response = next.run(request).await;
            // A 400 may be TrustHosts refusing an address other than APP_URL's.
            if !response.status().is_server_error() && response.status() != StatusCode::BAD_REQUEST {
                return Ok(response);
            }

            match unfinished(&origin).await {
                Some((report, _)) if report.problems() > 0 && is_inertia => Ok(lead_to_page(language, true)),
                Some((report, stage)) if report.problems() > 0 => {
                    Ok(page(&report, stage, language)?.with_status(StatusCode::SERVICE_UNAVAILABLE))
                }
                _ => Ok(response),
            }
        }
    }
}

/// Whether a person opens a page: not an image, a script or data that a page loads.
fn opens_a_page(request: &Request) -> bool {
    request.method() == Method::GET && request.header(ACCEPT).is_some_and(|types| types.contains("text/html"))
}

/// The report, unless setup is done. While the database doesn't answer, nothing says that it is.
async fn unfinished(origin: &str) -> Option<(diagnostics::Report, Stage)> {
    let database = diagnostics::database().await;
    let stage = if !diagnostics::answers(database) {
        Stage::Unknown
    } else if matches!(setup::completed().await, Ok(true)) {
        return None;
    } else {
        Stage::BeforeSetup
    };

    Some((diagnostics::run(database, origin).await, stage))
}

/// Inertia can't show a page that isn't its own: this answer makes it load the address in full.
fn lead_to_page(language: Language, is_inertia: bool) -> Response {
    let page = language.link(PATH);

    if is_inertia {
        StatusCode::CONFLICT
            .into_response()
            .with_header("x-inertia-location", page)
    } else {
        StatusCode::FOUND.into_response().with_header(LOCATION, page)
    }
}

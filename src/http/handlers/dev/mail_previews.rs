use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::mail::{self, PREVIEWS};
use crate::models::{Locale, Setting};

#[derive(Clone, Copy, Default, Deserialize, Serialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    #[default]
    Html,
    Text,
}

#[laravel::query]
pub struct PreviewOptions {
    locale: Option<Locale>,
    #[default]
    format: Format,
}

impl PreviewOptions {
    /// The language asked for, or the application's.
    async fn locale(&self) -> laravel::Result<Locale> {
        match self.locale {
            Some(locale) => Ok(locale),
            None => Ok(Setting::current().await?.locale),
        }
    }
}

/// The inbox: every email, with its subject in the chosen language.
pub async fn index(Query(options): Query<PreviewOptions>) -> laravel::Result<Page> {
    let locale = options.locale().await?;
    let emails = PREVIEWS
        .iter()
        .map(|preview| Ok(json!({ "id": preview.id, "subject": (preview.render)(locale)?.subject() })))
        .collect::<laravel::Result<Vec<_>>>()?;

    Ok(inertia::render(
        "Dev/MailPreviews",
        props! { emails, locale, format => options.format },
    ))
}

/// One email's body, for the inbox's frame: its HTML, or the plain text sent beside it.
pub async fn show(Params(id): Params<String>, Query(options): Query<PreviewOptions>) -> laravel::Result<Response> {
    let Some(preview) = mail::preview(&id) else {
        return Err(laravel::abort(404));
    };
    let email = (preview.render)(options.locale().await?)?;

    Ok(match options.format {
        Format::Html => email.into_response(),
        Format::Text => email.text().unwrap_or_default().to_owned().into_response(),
    })
}

use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::mail;
use crate::support::locale::Locale;

#[laravel::query]
pub struct Choices {
    email: Option<String>,
    #[default]
    locale: Locale,
    #[default]
    format: Format,
    #[default]
    width: Width,
}

#[derive(Default, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    #[default]
    Html,
    Text,
}

#[derive(Default, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Width {
    #[default]
    Desktop,
    Phone,
}

pub async fn show(Query(choices): Query<Choices>) -> laravel::Result<Page> {
    let previews = mail::previews();
    let preview = previews
        .iter()
        .find(|preview| choices.email.as_ref() == Some(&preview.key()))
        .or(previews.first())
        .ok_or_else(|| laravel::Error::msg("no email has a preview"))?;

    lang::set_locale(choices.locale.code());
    let email = preview.render()?;

    Ok(inertia::render(
        "Dev/Mail",
        props! {
            previews => previews
                .iter()
                .map(|preview| json!({ "key": preview.key(), "name": preview.name() }))
                .collect::<Vec<Value>>(),
            selected => json!({
                "email": preview.key(),
                "locale": choices.locale,
                "format": choices.format,
                "width": choices.width,
            }),
            email => json!({ "subject": email.subject(), "html": email.html(), "text": email.text() }),
        },
    ))
}

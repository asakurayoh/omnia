use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::support::locale::Locale;

#[laravel::query]
pub struct Choices {
    #[default]
    locale: Locale,
    #[default]
    page: SamplePage,
}

/// Two pages, to see the menu stay in place from one to the other.
#[derive(Default, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SamplePage {
    #[default]
    Components,
    Members,
}

pub async fn show(Query(choices): Query<Choices>) -> Page {
    lang::set_locale(choices.locale.code());
    head::merge(Head::new().title("Interface"));

    inertia::render(
        "Dev/Interface",
        props! { locale => choices.locale, page => choices.page },
    )
}

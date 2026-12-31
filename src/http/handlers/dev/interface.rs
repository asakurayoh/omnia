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
}

/// Two pages, to see the menu stay in place from one to the other.
#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SamplePage {
    #[default]
    Components,
    Members,
}

pub async fn show(Params(page): Params<Option<SamplePage>>, Query(choices): Query<Choices>) -> Page {
    lang::set_locale(choices.locale.code());

    let page = page.unwrap_or_default();
    head::merge(Head::new().title(match page {
        SamplePage::Components => lang::get!("Components"),
        SamplePage::Members => lang::get!("Members"),
    }));

    inertia::render("Dev/Interface", props! { locale => choices.locale, page => page })
}

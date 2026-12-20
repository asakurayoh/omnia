//! The help pages, written in Markdown under `docs/help/` and turned into HTML by `build.rs` when the application is
//! compiled.

use serde::Serialize;

use crate::models::Locale;

include!(concat!(env!("OUT_DIR"), "/help.rs"));

pub struct Page {
    pub slug: &'static str,
    pub section: &'static str,
    /// The permission a user needs to read the page; everyone reads a page without one.
    pub permission: Option<&'static str>,
    en: Content,
    fr: Content,
}

pub struct Content {
    pub title: &'static str,
    pub html: &'static str,
}

impl Page {
    pub fn find(slug: &str) -> Option<&'static Page> {
        PAGES.iter().find(|page| page.slug == slug)
    }

    pub fn content(&self, locale: Locale) -> &Content {
        match locale {
            Locale::En => &self.en,
            Locale::Fr => &self.fr,
        }
    }

    pub fn readable_with(&self, permissions: &[String]) -> bool {
        self.permission
            .is_none_or(|permission| permissions.iter().any(|name| name == permission))
    }
}

/// A section of the help index, with the pages a user may read.
#[derive(Serialize)]
pub struct Section {
    key: &'static str,
    pages: Vec<Entry>,
}

#[derive(Serialize)]
struct Entry {
    slug: &'static str,
    title: &'static str,
}

/// The sections with pages readable with these permissions, in their order, titled in this language.
pub fn sections_readable_with(permissions: &[String], locale: Locale) -> Vec<Section> {
    SECTIONS
        .iter()
        .map(|key| Section {
            key,
            pages: PAGES
                .iter()
                .filter(|page| page.section == *key && page.readable_with(permissions))
                .map(|page| Entry {
                    slug: page.slug,
                    title: page.content(locale).title,
                })
                .collect(),
        })
        .filter(|section| !section.pages.is_empty())
        .collect()
}

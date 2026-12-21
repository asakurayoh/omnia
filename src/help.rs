//! The help pages, written in Markdown under `docs/help/` and turned into HTML by `build.rs` when the application is
//! compiled.

use serde::Serialize;

use crate::models::Locale;

include!(concat!(env!("OUT_DIR"), "/help.rs"));

pub struct Page {
    pub slug: &'static str,
    pub section: &'static str,
    /// The permissions that let a user read the page, any of them; every signed-in user reads a page without any.
    pub permissions: &'static [&'static str],
    /// Readable by signed-out visitors too, never with a permission (`build.rs` checks).
    pub public: bool,
    en: Content,
    fr: Content,
}

/// Who reads the help: a signed-out visitor, or a signed-in user with the names of their permissions.
pub enum Reader {
    Visitor,
    User(Vec<String>),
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

    pub fn readable_by(&self, reader: &Reader) -> bool {
        match reader {
            Reader::Visitor => self.public,
            Reader::User(held) => {
                self.permissions.is_empty() || self.permissions.iter().any(|name| held.iter().any(|held| held == name))
            }
        }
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

/// The sections with pages this reader may read, in their order, titled in this language.
pub fn sections_readable_by(reader: &Reader, locale: Locale) -> Vec<Section> {
    SECTIONS
        .iter()
        .map(|key| Section {
            key,
            pages: PAGES
                .iter()
                .filter(|page| page.section == *key && page.readable_by(reader))
                .map(|page| Entry {
                    slug: page.slug,
                    title: page.content(locale).title,
                })
                .collect(),
        })
        .filter(|section| !section.pages.is_empty())
        .collect()
}

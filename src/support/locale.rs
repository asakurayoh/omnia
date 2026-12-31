use laravel::console::clap;
use laravel::lang;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

/// A language that Omnia is translated into.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Enum, clap::ValueEnum)]
#[serde(rename_all = "snake_case")]
pub enum Locale {
    #[default]
    En,
    Fr,
}

impl Locale {
    /// The language of the request. A regional language, like `fr_CA`, uses the translation of its language.
    pub fn current() -> Self {
        if lang::locale().starts_with("fr") {
            Self::Fr
        } else {
            Self::En
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Fr => "fr",
        }
    }
}

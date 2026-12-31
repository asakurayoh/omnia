//! The addresses of the main site's pages, in both languages.

use serde_json::{Value, json};

use crate::support::locale::Locale;

/// The path of a page in each language. The routes answer at both, and `in_main_language` redirects to the right one.
///
/// Reserve the first words in `RESERVED_ADDRESSES`.
pub struct Address {
    pub en: &'static str,
    pub fr: &'static str,
}

pub const SIGN_IN: Address = Address {
    en: "/login",
    fr: "/connexion",
};
pub const SIGN_IN_CODE: Address = Address {
    en: "/login/code",
    fr: "/connexion/code",
};
pub const SIGN_OUT: Address = Address {
    en: "/logout",
    fr: "/deconnexion",
};

const ALL: [&Address; 3] = [&SIGN_IN, &SIGN_IN_CODE, &SIGN_OUT];

impl Address {
    /// The path in the language of the request.
    pub fn path(&self) -> &'static str {
        match Locale::current() {
            Locale::En => self.en,
            Locale::Fr => self.fr,
        }
    }
}

/// The path of the same page in the language of the request.
pub fn translated(path: &str) -> Option<&'static str> {
    ALL.into_iter()
        .find(|address| [address.en, address.fr].contains(&path))
        .map(Address::path)
}

/// The addresses that the pages link to.
pub fn for_pages() -> Value {
    json!({
        "signIn": SIGN_IN.path(),
        "signInCode": SIGN_IN_CODE.path(),
        "signOut": SIGN_OUT.path(),
    })
}

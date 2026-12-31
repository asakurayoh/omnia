//! The addresses of the pages, in both languages.

use serde_json::{Value, json};

use crate::models::Space;
use crate::support::locale::Locale;

/// The path of a page in each language, with the same `{parameters}`. The routes answer at both, and
/// `in_current_language` redirects to the right one.
///
/// Reserve the first words of the main site's pages in `RESERVED_ADDRESSES`.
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
pub const ADMIN_SPACES: Address = Address {
    en: "/admin/spaces",
    fr: "/admin/espaces",
};
pub const ADMIN_NEW_SPACE: Address = Address {
    en: "/admin/spaces/create",
    fr: "/admin/espaces/creer",
};
pub const ADMIN_SPACE: Address = Address {
    en: "/admin/spaces/{space}",
    fr: "/admin/espaces/{space}",
};
pub const ADMIN_SPACE_CLOSURE: Address = Address {
    en: "/admin/spaces/{space}/closure",
    fr: "/admin/espaces/{space}/fermeture",
};
pub const ADMIN_SPACE_DELETION: Address = Address {
    en: "/admin/spaces/{space}/deletion",
    fr: "/admin/espaces/{space}/suppression",
};
pub const ADMIN_INSTALLATION: Address = Address {
    en: "/admin/settings",
    fr: "/admin/reglages",
};
pub const PROFILE: Address = Address {
    en: "/profile",
    fr: "/profil",
};
pub const PROFILE_EMAIL: Address = Address {
    en: "/profile/email",
    fr: "/profil/courriel",
};
pub const CONFIRM_EMAIL: Address = Address {
    en: "/profile/email/confirm",
    fr: "/profil/courriel/confirmer",
};
pub const UNDO_EMAIL: Address = Address {
    en: "/profile/email/undo",
    fr: "/profil/courriel/annuler",
};
pub const OTHER_SESSIONS: Address = Address {
    en: "/profile/sessions",
    fr: "/profil/sessions",
};

/// The pages of the main site.
pub const MAIN_SITE: &[&Address] = &[
    &SIGN_IN,
    &SIGN_IN_CODE,
    &SIGN_OUT,
    &PROFILE,
    &PROFILE_EMAIL,
    &CONFIRM_EMAIL,
    &UNDO_EMAIL,
    &OTHER_SESSIONS,
    &ADMIN_SPACES,
    &ADMIN_NEW_SPACE,
    &ADMIN_SPACE,
    &ADMIN_SPACE_CLOSURE,
    &ADMIN_SPACE_DELETION,
    &ADMIN_INSTALLATION,
];

/// The pages of a space, which start with `/{tenant}`.
pub const SPACES: &[&Address] = &[];

impl Address {
    /// The path in the language of the request.
    pub fn path(&self) -> &'static str {
        self.path_in(Locale::current())
    }

    fn path_in(&self, language: Locale) -> &'static str {
        match language {
            Locale::En => self.en,
            Locale::Fr => self.fr,
        }
    }

    /// The whole address, for an email. Its host comes from the configuration: the request's could be forged.
    pub fn url(&self, language: Locale) -> String {
        whole(self.path_in(language))
    }

    /// The path in the language of the request, with the values of its parameters.
    pub fn with<'a>(&self, value: impl Fn(&str) -> Option<&'a str>) -> String {
        self.path()
            .split('/')
            .map(|segment| {
                segment
                    .strip_prefix('{')
                    .and_then(|name| value(name.trim_end_matches('}')))
                    .unwrap_or(segment)
            })
            .collect::<Vec<_>>()
            .join("/")
    }
}

/// The whole address of a space, for an email.
pub fn of_space(space: &Space) -> String {
    whole(&format!("/{}", space.address))
}

fn whole(path: &str) -> String {
    let site = &laravel::config().app.url;

    format!("{}{path}", site.trim_end_matches('/'))
}

/// The addresses that the pages link to.
pub fn for_pages() -> Value {
    json!({
        "signIn": SIGN_IN.path(),
        "signInCode": SIGN_IN_CODE.path(),
        "signOut": SIGN_OUT.path(),
        "profile": PROFILE.path(),
        "profileEmail": PROFILE_EMAIL.path(),
        "confirmEmail": CONFIRM_EMAIL.path(),
        "undoEmail": UNDO_EMAIL.path(),
        "otherSessions": OTHER_SESSIONS.path(),
        "adminSpaces": ADMIN_SPACES.path(),
        "adminNewSpace": ADMIN_NEW_SPACE.path(),
        "adminInstallation": ADMIN_INSTALLATION.path(),
    })
}

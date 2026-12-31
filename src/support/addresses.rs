//! The addresses of the pages, in both languages.

use laravel::str::Ulid;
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

/// The page of the links that invite someone to a space. Both languages have the same word.
pub const INVITATION: &str = "/invitation";
pub const INVITATION_SESSION: &str = "/invitation/session";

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
/// The visit of a superadmin in a space.
pub const ADMIN_SPACE_VISIT: Address = Address {
    en: "/admin/spaces/{space}/visit",
    fr: "/admin/espaces/{space}/visite",
};
/// The invitation of the first manager of a space.
pub const ADMIN_SPACE_MANAGER: Address = Address {
    en: "/admin/spaces/{space}/manager",
    fr: "/admin/espaces/{space}/responsable",
};
/// A request about a manager, for a superadmin to decide.
pub const ADMIN_SPACE_REQUEST: Address = Address {
    en: "/admin/spaces/{space}/requests/{request}",
    fr: "/admin/espaces/{space}/demandes/{request}",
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

pub const MEMBERS: Address = Address {
    en: "/{tenant}/members",
    fr: "/{tenant}/membres",
};
pub const MEMBER: Address = Address {
    en: "/{tenant}/members/{member}",
    fr: "/{tenant}/membres/{member}",
};
pub const SPACE_INVITATIONS: Address = Address {
    en: "/{tenant}/members/invitations",
    fr: "/{tenant}/membres/invitations",
};
pub const SPACE_INVITATION: Address = Address {
    en: "/{tenant}/members/invitations/{invitation}",
    fr: "/{tenant}/membres/invitations/{invitation}",
};
pub const SPACE_LANGUAGE: Address = Address {
    en: "/{tenant}/language",
    fr: "/{tenant}/langue",
};
pub const SPACE_SETTINGS: Address = Address {
    en: "/{tenant}/settings",
    fr: "/{tenant}/reglages",
};
/// Both languages have the same word, so it needs a single route.
pub const SPACE_JOURNAL: Address = Address {
    en: "/{tenant}/journal",
    fr: "/{tenant}/journal",
};
pub const ITEM_TYPES: Address = Address {
    en: "/{tenant}/item-types",
    fr: "/{tenant}/types-d-items",
};
pub const NEW_ITEM_TYPE: Address = Address {
    en: "/{tenant}/item-types/create",
    fr: "/{tenant}/types-d-items/creer",
};
pub const ITEM_TYPE_ORDER: Address = Address {
    en: "/{tenant}/item-types/order",
    fr: "/{tenant}/types-d-items/ordre",
};
pub const ITEM_TYPE: Address = Address {
    en: "/{tenant}/item-types/{type}",
    fr: "/{tenant}/types-d-items/{type}",
};
/// The fields of an item type.
pub const FIELDS: Address = Address {
    en: "/{tenant}/item-types/{type}/fields",
    fr: "/{tenant}/types-d-items/{type}/champs",
};
pub const NEW_FIELD: Address = Address {
    en: "/{tenant}/item-types/{type}/fields/create",
    fr: "/{tenant}/types-d-items/{type}/champs/creer",
};
pub const FIELD_ORDER: Address = Address {
    en: "/{tenant}/item-types/{type}/fields/order",
    fr: "/{tenant}/types-d-items/{type}/champs/ordre",
};
pub const FIELD: Address = Address {
    en: "/{tenant}/item-types/{type}/fields/{field}",
    fr: "/{tenant}/types-d-items/{type}/champs/{field}",
};
/// Sharing a field of an item type.
pub const FIELD_SHARING: Address = Address {
    en: "/{tenant}/item-types/{type}/fields/{field}/sharing",
    fr: "/{tenant}/types-d-items/{type}/champs/{field}/partage",
};
/// The shared fields that an item type can add.
pub const MISSING_SHARED_FIELDS: Address = Address {
    en: "/{tenant}/item-types/{type}/shared-fields",
    fr: "/{tenant}/types-d-items/{type}/champs-partages",
};
/// The shared fields of the space.
pub const SHARED_FIELDS: Address = Address {
    en: "/{tenant}/shared-fields",
    fr: "/{tenant}/champs-partages",
};
pub const NEW_SHARED_FIELD: Address = Address {
    en: "/{tenant}/shared-fields/create",
    fr: "/{tenant}/champs-partages/creer",
};
pub const SHARED_FIELD: Address = Address {
    en: "/{tenant}/shared-fields/{field}",
    fr: "/{tenant}/champs-partages/{field}",
};
/// The request about a manager, for the others.
pub const MEMBER_REQUEST: Address = Address {
    en: "/{tenant}/members/{member}/request",
    fr: "/{tenant}/membres/{member}/demande",
};
/// The same request, for the manager it is about: the link of the email.
pub const AGREEMENT: Address = Address {
    en: "/{tenant}/agreement/{request}",
    fr: "/{tenant}/accord/{request}",
};
pub const LEAVE_SPACE: Address = Address {
    en: "/{tenant}/leave",
    fr: "/{tenant}/quitter",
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
    &ADMIN_SPACE_VISIT,
    &ADMIN_SPACE_MANAGER,
    &ADMIN_SPACE_REQUEST,
    &ADMIN_INSTALLATION,
];

/// The pages of a space, which start with `/{tenant}`.
pub const SPACES: &[&Address] = &[
    &MEMBERS,
    &MEMBER,
    &MEMBER_REQUEST,
    &SPACE_INVITATIONS,
    &SPACE_INVITATION,
    &SPACE_LANGUAGE,
    &SPACE_SETTINGS,
    &ITEM_TYPES,
    &NEW_ITEM_TYPE,
    &ITEM_TYPE_ORDER,
    &ITEM_TYPE,
    &FIELDS,
    &NEW_FIELD,
    &FIELD_ORDER,
    &FIELD,
    &FIELD_SHARING,
    &MISSING_SHARED_FIELDS,
    &SHARED_FIELDS,
    &NEW_SHARED_FIELD,
    &SHARED_FIELD,
    &AGREEMENT,
    &LEAVE_SPACE,
];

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

    /// The whole address, for an email.
    pub fn url(&self, language: Locale) -> String {
        site_url(self.path_in(language))
    }

    /// The path of a page of a space, in the language of the request.
    pub fn in_space(&self, space: &Space) -> String {
        self.with(|name| (name == "tenant").then_some(space.address.as_str()))
    }

    /// The path of a page of a space about one of its records: the other parameter is the ID.
    pub fn in_space_with(&self, space: &Space, id: impl ToString) -> String {
        let id = id.to_string();

        self.with(|name| Some(if name == "tenant" { &space.address } else { &id }))
    }

    /// The path of the page of a field of an item type.
    pub fn of_field(&self, space: &Space, item_type: Ulid, field: Ulid) -> String {
        let (item_type, field) = (item_type.to_string(), field.to_string());

        self.with(|name| {
            Some(match name {
                "tenant" => &space.address,
                "type" => &item_type,
                _ => &field,
            })
        })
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

/// The whole address of a path, for an email. Its host comes from the configuration: the request's could be forged.
pub fn site_url(path: &str) -> String {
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

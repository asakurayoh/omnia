//! The activity log as its page shows it. The `activity_log` table and its `Activity` model belong to
//! `spatie-laravel-activitylog`; the models and actions that write to it name their log.

use laravel::auth::policy;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use spatie_activitylog::{Activity, LogOptions, Model, ModelKey};
use spatie_permission::HasRoles;

use crate::models::{User, permissions};

const PER_PAGE: u64 = 50;

/// The logs that the application writes, which the page filters by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum LogName {
    Security,
    Users,
    Settings,
    ItemTypes,
    EntityTypes,
    Items,
    Entities,
}

impl LogName {
    /// The options of a model whose changes go to this log, before choosing its columns with `log_only`: only the
    /// columns that changed, and no entry when none did.
    pub fn options(self) -> LogOptions {
        LogOptions::defaults()
            .use_log_name(self.as_str())
            .log_only_dirty()
            .dont_log_empty_changes()
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Security => "security",
            Self::Users => "users",
            Self::Settings => "settings",
            Self::ItemTypes => "item_types",
            Self::EntityTypes => "entity_types",
            Self::Items => "items",
            Self::Entities => "entities",
        }
    }
}

/// Who did something, when it's not a user: the page shows it in brackets, like [Console].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Author {
    /// A console command.
    Console,
    /// A dev toolbar shortcut.
    DevToolbar,
    /// Setup, before the first administrator exists.
    Setup,
    /// Someone not signed in, such as a refused sign-in.
    Visitor,
}

impl Author {
    const ALL: [Self; 4] = [Self::Console, Self::DevToolbar, Self::Setup, Self::Visitor];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Console => "console",
            Self::DevToolbar => "dev_toolbar",
            Self::Setup => "setup",
            Self::Visitor => "visitor",
        }
    }
}

/// The author the page filters by: a user, or one of the others, as the address gives it (`?author=console`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuthorFilter {
    User(u64),
    Other(Author),
}

impl AuthorFilter {
    /// None for a value that is neither, which the page then ignores.
    pub fn parse(value: &str) -> Option<Self> {
        match Author::ALL.into_iter().find(|author| author.as_str() == value) {
            Some(author) => Some(Self::Other(author)),
            None => value.parse().ok().map(Self::User),
        }
    }
}

/// One line of the log. The page words it in the application's language from its event and subject type, and
/// names the subject from `properties`, since the subject itself may be gone.
#[derive(Debug, Serialize)]
pub struct ActivityEntry {
    pub id: i64,
    pub log: Option<String>,
    pub event: Option<String>,
    pub subject_type: Option<String>,
    /// Who did it: `user`, or another [`Author`].
    pub causer_type: Option<String>,
    /// The user who did it, when `causer_type` is `user`.
    pub causer_id: Option<String>,
    /// The values before (`old`) and after (`attributes`) a change.
    pub changes: Value,
    pub properties: Value,
    pub created_at: Timestamp,
}

impl ActivityEntry {
    /// A page of the log, newest first, of the `log` and the `author` given.
    pub async fn page(log: Option<LogName>, author: Option<AuthorFilter>) -> laravel::Result<Paginator<Self>> {
        Ok(Activity::query()
            .filter(Activity::log_name.eq_if_some(log.map(LogName::as_str)))
            .filter(author.map(|author| match author {
                AuthorFilter::User(user) => {
                    Activity::causer_type.eq(User::META.morph)
                        & Activity::causer_id.eq(ModelKey::from(user.to_string()))
                }
                AuthorFilter::Other(author) => Activity::causer_type.eq(author.as_str()),
            }))
            .order_by(Activity::id.desc())
            .paginate(PER_PAGE)
            .await?
            .map(Self::from))
    }
}

impl From<Activity> for ActivityEntry {
    fn from(activity: Activity) -> Self {
        Self {
            id: activity.id,
            log: activity.log_name,
            event: activity.event,
            subject_type: activity.subject_type,
            causer_type: activity.causer_type,
            causer_id: activity.causer_id.map(String::from),
            changes: activity.attribute_changes,
            properties: activity.properties,
            created_at: activity.created_at,
        }
    }
}

/// Only users allowed to view the activity log read it.
pub struct ActivityLogPolicy;

#[policy]
impl ActivityLogPolicy {
    pub async fn view(user: &User) -> laravel::Result<bool> {
        user.has_permission_to(permissions::VIEW_ACTIVITY_LOG).await
    }
}

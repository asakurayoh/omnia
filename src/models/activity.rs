//! The activity log as its page shows it. The `activity_log` table and its `Activity` model belong to
//! `spatie-laravel-activitylog`; the models and actions that write to it name their log.

use std::collections::{HashMap, HashSet};

use laravel::auth::policy;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use spatie_activitylog::{Activity, LogOptions, Model, ModelKey, ModelRef};
use spatie_permission::HasRoles;

use crate::models::{ActivityFilters, User, permissions};

const PER_PAGE: u64 = 50;

/// The changes of a history sent at once.
const HISTORY_PER_PAGE: u64 = 30;

/// What a history needs of an entry's properties: the names its values had, what happened to its images, the title of an
/// entity merged into it, and the AI assistant that wrote it.
const HISTORY_PROPERTIES: [&str; 10] = [
    "labels",
    "entities",
    "link_values",
    "dates",
    "image",
    "galleries",
    "links",
    "items",
    "merged",
    "assistant",
];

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
}

impl Author {
    const ALL: [Self; 1] = [Self::Console];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Console => "console",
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
    /// A page of the log, newest first, of the entries that match the `filters`.
    pub async fn page(filters: &ActivityFilters) -> laravel::Result<Paginator<Self>> {
        Ok(filters
            .query()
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

/// The changes of one item or entity, newest first. Most of its readers may not view the activity log.
#[derive(Debug, Serialize)]
pub struct History {
    entries: Vec<HistoryEntry>,
    /// The `cursor` of the older changes, if any.
    next: Option<String>,
}

/// One change of a [`History`]: only what its dialog shows, never the rest of what the log keeps.
#[derive(Debug, Serialize)]
struct HistoryEntry {
    id: i64,
    event: Option<String>,
    subject_type: Option<String>,
    changes: Value,
    properties: Map<String, Value>,
    created_at: Timestamp,
    /// Left out, rather than empty, for those who may not know it.
    #[serde(skip_serializing_if = "Option::is_none")]
    author: Option<HistoryAuthor>,
}

/// Who made a change, as [`ActivityEntry`] has it, with the user's name while they exist.
#[derive(Debug, Serialize)]
struct HistoryAuthor {
    causer_type: Option<String>,
    causer_id: Option<String>,
    name: Option<String>,
}

impl History {
    /// A page of the changes of `subject`, from the request's `cursor`, with their authors only when `with_authors`.
    pub async fn of<M: Model>(subject: &M, with_authors: bool) -> laravel::Result<Self> {
        let subject = ModelRef::of(subject);
        let page = Activity::query()
            .filter(Activity::subject_type.eq(subject.kind))
            .filter(Activity::subject_id.eq(ModelKey::from(subject.id)))
            .order_by(Activity::id.desc())
            .cursor_paginate(HISTORY_PER_PAGE)
            .await?;
        let next = page.next_cursor();
        let activities = page.into_items();
        let names = if with_authors {
            names_of_authors(&activities).await?
        } else {
            HashMap::new()
        };

        let entries = activities
            .into_iter()
            .map(|activity| HistoryEntry {
                author: with_authors.then(|| HistoryAuthor::of(&activity, &names)),
                id: activity.id,
                event: activity.event,
                subject_type: activity.subject_type,
                changes: activity.attribute_changes,
                properties: shown_in_history(activity.properties),
                created_at: activity.created_at,
            })
            .collect();

        Ok(Self { entries, next })
    }
}

impl HistoryAuthor {
    fn of(activity: &Activity, names: &HashMap<u64, String>) -> Self {
        Self {
            causer_type: activity.causer_type.clone(),
            causer_id: activity.causer_id.clone().map(String::from),
            name: user_id(activity).and_then(|id| names.get(&id).cloned()),
        }
    }
}

fn shown_in_history(properties: Value) -> Map<String, Value> {
    let Value::Object(mut properties) = properties else {
        return Map::new();
    };
    properties.retain(|name, _| HISTORY_PROPERTIES.contains(&name.as_str()));

    properties
}

/// The id of the user who did it, if it was one.
fn user_id(activity: &Activity) -> Option<u64> {
    activity
        .causer_id
        .as_deref()
        .filter(|_| activity.causer_type.as_deref() == Some(User::META.morph))?
        .parse()
        .ok()
}

async fn names_of_authors(activities: &[Activity]) -> laravel::Result<HashMap<u64, String>> {
    let ids: HashSet<u64> = activities.iter().filter_map(user_id).collect();

    Ok(User::query()
        .filter(User::id.is_in(ids))
        .get()
        .await?
        .into_iter()
        .map(|user| (user.id, user.name))
        .collect())
}

/// Only users allowed to view the activity log read it.
pub struct ActivityLogPolicy;

#[policy]
impl ActivityLogPolicy {
    pub async fn view(user: &User) -> laravel::Result<bool> {
        user.has_permission_to(permissions::VIEW_ACTIVITY_LOG).await
    }
}

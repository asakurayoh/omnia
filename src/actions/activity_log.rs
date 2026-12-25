//! Writing the entries that model events don't, and keeping the log within its retention period.

use std::future::Future;

use laravel::db::{self, Condition, col};
use laravel::prelude::*;
use serde_json::{Map, Value};
use spatie_activitylog::{
    Activity, ActivityLog, ActivityModel, Attributes, Model, ModelRef, ModelSnapshot, with_causer,
};

use crate::models::{Author, Entity, Item, LogName, User};

tokio::task_local! {
    /// The name of the AI assistant that writes, if one does.
    static ASSISTANT: String;
}

/// One entry to record: `event` in `log`, about `subject` if any.
pub struct Entry<'a> {
    log: LogName,
    event: &'a str,
    /// The user who did it; otherwise whoever the request or command is attributed to, if anyone.
    causer: Option<&'a User>,
    subject: Option<ModelRef>,
    /// `old` and new `attributes`, as a model's entry has them.
    changes: Option<Attributes>,
    /// A JSON object.
    properties: Value,
}

impl<'a> Entry<'a> {
    pub fn new(log: LogName, event: &'a str) -> Self {
        Self {
            log,
            event,
            causer: None,
            subject: None,
            changes: None,
            properties: Value::Object(Attributes::new()),
        }
    }

    pub fn by(mut self, user: &'a User) -> Self {
        self.causer = Some(user);
        self
    }

    pub fn about<M: Model>(mut self, model: &M) -> Self {
        self.subject = Some(ModelRef::of(model));
        self
    }

    /// About the `M` whose key is `key`, without loading it.
    pub fn about_key<M: Model>(mut self, key: impl ToString) -> Self {
        self.subject = Some(ModelRef::new(M::META.morph, key));
        self
    }

    /// The values of the changed columns, before (`old`) and after (`attributes`), as a model's entry has them.
    pub fn changes(mut self, old: Map<String, Value>, attributes: Map<String, Value>) -> Self {
        self.changes = Some(Attributes::from_iter([
            ("old".to_owned(), Value::Object(old)),
            ("attributes".to_owned(), Value::Object(attributes)),
        ]));
        self
    }

    pub fn with(mut self, properties: Value) -> Self {
        self.properties = properties;
        self
    }

    pub async fn record(self) -> laravel::Result<()> {
        let logger = ActivityLog::default();
        let mut activity = logger
            .activity()
            .in_log(self.log.as_str())
            .event(self.event)
            .with_properties(serde_json::from_value(self.properties)?);
        if let Some(user) = self.causer {
            activity = activity.caused_by(ModelRef::of(user));
        }
        if let Some(subject) = self.subject {
            activity = activity.performed_on(subject);
        }
        if let Some(changes) = self.changes {
            activity = activity.with_changes(changes);
        }

        activity.log(self.event).await?;

        Ok(())
    }
}

/// Record the entry of a write to `model`, as its model event would, with `properties` in addition. The write itself
/// runs in `without_logging`. `old` is the model before an update.
pub async fn record_event<M: ActivityModel>(
    model: &M,
    event: &str,
    old: Option<&M>,
    mut properties: Map<String, Value>,
) -> laravel::Result<()> {
    if let Ok(assistant) = ASSISTANT.try_with(String::clone) {
        properties.insert("assistant".into(), assistant.into());
    }
    let logger = ActivityLog::default();
    logger.before_logging(move |activity| {
        activity.properties.extend(properties.clone());
        Ok(())
    });
    let old: Option<ModelSnapshot> = old.map(ActivityModel::activity_snapshot).transpose()?;
    logger.record_event(model, event, old.as_ref()).await?;

    Ok(())
}

/// Run `future` with what it records attributed to `author`, unless an entry names its user.
pub async fn as_author<F: Future>(author: Author, future: F) -> F::Output {
    with_causer(Some(ModelRef::new(author.as_str(), author.as_str())), future).await
}

/// Run `future` with what it records attributed to `user`, unless an entry names its user.
pub async fn as_user<F: Future>(user: &User, future: F) -> F::Output {
    with_causer(Some(ModelRef::of(user)), future).await
}

/// Run `future` with the items and the entities it writes recorded as written through the AI assistant `name`. They stay
/// the user's.
pub async fn through_assistant<F: Future>(name: &str, future: F) -> F::Output {
    ASSISTANT.scope(name.to_owned(), future).await
}

/// Empty the log: only the dev toolbar does it.
pub async fn clear() -> laravel::Result<()> {
    Activity::query().delete().await?;

    Ok(())
}

/// Delete the activities older than the retention period, a year by default, but for those of the items and entities
/// that still exist: their history lasts as long as they do. The scheduler runs it daily.
pub async fn prune() -> laravel::Result<()> {
    let days = ActivityLog::default().config().clean_after_days;

    Activity::query()
        .filter(Activity::created_at.lt(laravel::now() - i64::from(days).days()))
        .filter(!about_existing::<Item>())
        .filter(!about_existing::<Entity>())
        .delete()
        .await?;

    Ok(())
}

/// Whether an activity is about an `M` that still exists.
fn about_existing<M: Model>() -> Condition {
    let (activities, table) = (Activity::META.table, M::META.table);

    db::exists(
        db::table(table)
            .select([format!("{table}.id")])
            .filter(col(format!("{activities}.subject_type")).eq(M::META.morph))
            .filter(col(format!("{table}.id")).eq(col(format!("{activities}.subject_id")))),
    )
}

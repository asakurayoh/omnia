//! The filters of the activity log, as its address holds them.

use laravel::db::{self, Builder};
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use laravel::time::tz::TimeZone;
use serde::{Deserialize, Serialize};
use spatie_activitylog::{Activity, Model, ModelKey};

use crate::models::{AuthorFilter, EntityType, ItemType, LogName, User};

/// What an entry did, which gives its icon its color: the page decides it the same way, in `actionOf`
/// (`resources/js/components/activity-log/action.ts`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ActivityAction {
    Added,
    Edited,
    Deleted,
    /// Any event that is none of the others, or no event.
    Other,
}

impl ActivityAction {
    const ADDED: [&str; 2] = ["created", "shared_property_added"];
    const EDITED: [&str; 1] = ["updated"];
    const DELETED: [&str; 2] = ["deleted", "shared_property_removed"];

    fn condition(self) -> db::Condition {
        match self {
            Self::Added => Activity::event.is_in(Self::ADDED),
            Self::Edited => Activity::event.is_in(Self::EDITED),
            Self::Deleted => Activity::event.is_in(Self::DELETED),
            Self::Other => {
                Activity::event.is_null()
                    | Activity::event.is_not_in([&Self::ADDED[..], &Self::EDITED, &Self::DELETED].concat())
            }
        }
    }
}

/// What the address asks for. A value that makes no sense is ignored, never an error, so that a bookmark keeps working.
#[laravel::query]
#[derive(Serialize)]
pub struct ActivityFilters {
    log: Option<LogName>,
    /// An item type or an entity type.
    #[serde(rename = "type")]
    type_id: Option<Ulid>,
    action: Option<ActivityAction>,
    /// A user's id, or another author like `console`.
    #[validate(max_length(32))]
    author: Option<String>,
    /// One day, or else those between `from` and `to`, both included, either of which can be missing.
    date: Option<Date>,
    from: Option<Date>,
    to: Option<Date>,
    /// The time zone of these days, like `America/Toronto`; UTC without it.
    #[validate(max_length(64))]
    tz: Option<String>,
}

impl ActivityFilters {
    /// Only what filters something, so that the page and its links don't keep the rest: a type must be one of
    /// `item_types` or of `entity_types`.
    pub fn known(mut self, item_types: &[ItemType], entity_types: &[EntityType]) -> Self {
        self.type_id = self.type_id.filter(|id| {
            item_types.iter().any(|item_type| item_type.id == *id)
                || entity_types.iter().any(|entity_type| entity_type.id == *id)
        });
        self.author = self.author.filter(|author| AuthorFilter::parse(author).is_some());

        self.tz = self.tz.filter(|name| TimeZone::get(name).is_ok());
        let time_zone = self.time_zone();
        let known = |day: Option<Date>| day.filter(|day| limits(*day, &time_zone).is_some());
        self.date = known(self.date);
        (self.from, self.to) = match self.date {
            Some(_) => (None, None),
            None => (known(self.from), known(self.to)),
        };
        if self.date.or(self.from).or(self.to).is_none() {
            self.tz = None;
        }

        self
    }

    fn time_zone(&self) -> TimeZone {
        self.tz
            .as_deref()
            .and_then(|name| TimeZone::get(name).ok())
            .unwrap_or(TimeZone::UTC)
    }

    /// The entries that match them all.
    pub(super) fn query(&self) -> Builder<Activity> {
        let time_zone = self.time_zone();
        let first = self.date.or(self.from).and_then(|day| limits(day, &time_zone));
        let last = self.date.or(self.to).and_then(|day| limits(day, &time_zone));

        Activity::query()
            .filter(Activity::log_name.eq_if_some(self.log.map(LogName::as_str)))
            .filter(self.type_id.map(of_type))
            .filter(self.action.map(ActivityAction::condition))
            .filter(self.author.as_deref().and_then(AuthorFilter::parse).map(by_author))
            .filter(first.map(|(start, _)| Activity::created_at.ge(start)))
            .filter(last.map(|(_, end)| Activity::created_at.lt(end)))
    }
}

/// The start of a day and that of the next one, in this time zone: a day when the clocks change has 23 or 25 hours.
/// `None` for the dates that the database or the calendar can't hold.
pub(super) fn limits(day: Date, time_zone: &TimeZone) -> Option<(Timestamp, Timestamp)> {
    let start_of = |day: Date| Some(day.to_zoned_datetime(time_zone.clone()).ok()?.timestamp());
    if day.year() < 1 {
        return None;
    }

    Some((start_of(day)?, start_of(day.tomorrow().ok()?)?))
}

/// What happened to the items or the entities of a type, to the type itself and to its properties. The entry of a
/// property that links to a type names that type in its changes, which don't count.
fn of_type(id: Ulid) -> db::Condition {
    let id = id.to_string();
    let is_subject = Activity::subject_type.is_in([ItemType::META.morph, EntityType::META.morph])
        & Activity::subject_id.eq(ModelKey::from(id.clone()));

    is_subject | db::raw!("(properties ->> 'item_type_id' = {id} OR properties ->> 'entity_type_id' = {id})")
}

fn by_author(author: AuthorFilter) -> db::Condition {
    match author {
        AuthorFilter::User(user) => {
            Activity::causer_type.eq(User::META.morph) & Activity::causer_id.eq(ModelKey::from(user.to_string()))
        }
        AuthorFilter::Other(author) => Activity::causer_type.eq(author.as_str()),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::ActivityAction;

    /// The page's side checks its own events against the same list, in `action.test.ts`.
    #[test]
    fn the_events_of_each_action_are_those_of_the_page() {
        let recorded: BTreeMap<&str, &str> =
            serde_json::from_str(include_str!("../../tests/fixtures/activity-actions.json")).expect("the actions");
        let colored: BTreeMap<&str, &str> = recorded.into_iter().filter(|(_, action)| *action != "other").collect();
        let filtered: BTreeMap<&str, &str> = [
            (&ActivityAction::ADDED[..], "added"),
            (&ActivityAction::EDITED, "edited"),
            (&ActivityAction::DELETED, "deleted"),
        ]
        .into_iter()
        .flat_map(|(events, action)| events.iter().map(move |event| (*event, action)))
        .collect();

        assert_eq!(filtered, colored);
    }
}

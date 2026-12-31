//! Superadmins who help in a space, with the rights of a manager, for an hour at most. Its journal tells when each
//! visit started and ended.
//!
//! No job watches the hour: the end follows from the date, and it is written before anyone can read the journal or add
//! to it.

use std::time::Duration;

use laravel::model::create;
use laravel::time::Timestamp;
use laravel::{context, db};
use serde_json::json;

use crate::actions::{journal, memberships, sessions};
use crate::models::{Space, SpaceState, User, Visit};

const DURATION: Duration = Duration::from_secs(3600);

/// What the context of a request knows while a visitor makes it.
const IN_CONTEXT: &str = "during_visit";

/// Why a visit ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// Also by entering another space.
    Left,
    HourPassed,
    RightTakenAway,
    /// The space is open to them as a member.
    BecameMember,
}

impl End {
    fn code(self) -> &'static str {
        match self {
            Self::Left => "departure",
            Self::HourPassed => "hour",
            Self::RightTakenAway => "right",
            Self::BecameMember => "membership",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    UnderWay,
    /// Its hour passed, and the visitor doesn't know yet.
    Over,
}

/// Open the space to a superadmin, and end the visit that they had elsewhere. A member needs no visit, unless the space
/// is closed.
pub async fn enter(by: &User, space: &Space) -> laravel::Result<()> {
    let (previous, started) = db::connection("postgres")?
        .transaction(async |_| {
            // Locked, so that the right can't be taken away meanwhile, and two spaces can't be entered at once...
            let by = sessions::locked(by.id).await?;
            laravel::abort_unless(by.superadmin, 404)?;
            let space = Space::not_deleted().find_or_fail(space.id).await?;
            let is_open_to_them = space.state == SpaceState::Open && memberships::role(&by, &space).await?.is_some();

            let previous = locked(of(&by)).await?;
            if let Some(visit) = &previous
                && visit.space_id == space.id
                && !visit.is_over()
                && !is_open_to_them
            {
                return Ok((None, false));
            }
            if let Some(visit) = &previous {
                delete(visit).await?;
            }
            if !is_open_to_them {
                create!(Visit {
                    user_id: by.id,
                    space_id: space.id,
                    expires_at: laravel::now().timestamp() + DURATION
                })
                .await?;
            }

            Ok((previous, !is_open_to_them))
        })
        .await?;

    if let Some(visit) = previous {
        let end = if visit.space_id == space.id {
            End::BecameMember
        } else {
            End::Left
        };
        record_end(by, &visit, end).await?;
    }
    // Someone who leaves from another tab at this very moment may write the end first...
    if started {
        journal::record(space, by, "visit.started", json!({})).await;
    }

    Ok(())
}

pub async fn leave(by: &User, space: &Space) -> laravel::Result<()> {
    end(by, space, End::Left).await
}

/// Forget the visit of someone who loses the superadmin right, in the transaction that takes it away. Once it is
/// committed, call `record_end`.
pub async fn take(user: &User) -> laravel::Result<Option<Visit>> {
    let visit = locked(of(user)).await?;
    if let Some(visit) = &visit {
        delete(visit).await?;
    }

    Ok(visit)
}

/// The visit of this person in the space, for each of their requests. That its hour passed is only told once.
///
/// A member of an open space has their own role there, so their visit ends if the space reopened or if they just joined
/// it.
pub async fn check(user: &User, space: &Space, is_member: bool) -> laravel::Result<Option<State>> {
    if !user.superadmin {
        return Ok(None);
    }
    let Some(visit) = to(user, space).first().await? else {
        return Ok(None);
    };
    if is_member && space.state == SpaceState::Open {
        end(user, space, End::BecameMember).await?;
        return Ok(None);
    }
    if !visit.is_over() {
        return Ok(Some(State::UnderWay));
    }

    end_overdue(space).await?;
    delete(&visit).await?;

    Ok(Some(State::Over))
}

/// Whether this person visits the space, without telling them anything.
pub async fn is_visiting(user: &User, space: &Space) -> laravel::Result<bool> {
    let visit = to(user, space).first().await?;

    Ok(user.superadmin && visit.is_some_and(|visit| !visit.is_over()))
}

/// Remember, until the end of the request and in the jobs that it queues, that a visitor makes it.
pub fn mark_request() {
    context::add_hidden(IN_CONTEXT, true);
}

/// Whether a visitor makes the current request.
pub fn is_under_way() -> bool {
    context::get_hidden(IN_CONTEXT).unwrap_or(false)
}

/// Write in the journal the end of the visits of the space whose hour passed.
pub async fn end_overdue(space: &Space) -> laravel::Result<()> {
    let overdue = Visit::query()
        .filter(Visit::space_id.eq(space.id) & Visit::ended_at.is_null())
        .filter(Visit::expires_at.le(laravel::now().timestamp()))
        .order_by(Visit::expires_at)
        .with(Visit::user)
        .get()
        .await?;

    for visit in overdue {
        let ended = Visit::query()
            .filter(Visit::id.eq(visit.id) & Visit::ended_at.is_null())
            .update()
            .ended_at(visit.expires_at)
            .await?;
        // Two requests may find it at once, and it is written once...
        if ended > 0 {
            write_end(space, &visit.user, End::HourPassed, visit.expires_at).await;
        }
    }

    Ok(())
}

/// Make the hour of this person's visit pass. Only the development tools call it.
pub async fn expire(user: &User) -> laravel::Result<()> {
    of(user)
        .filter(Visit::ended_at.is_null())
        .update()
        .expires_at(laravel::now())
        .await
        .map(drop)
}

async fn end(user: &User, space: &Space, end: End) -> laravel::Result<()> {
    let ended = db::connection("postgres")?
        .transaction(async |_| {
            let visit = locked(to(user, space)).await?;
            if let Some(visit) = &visit {
                delete(visit).await?;
            }

            Ok(visit)
        })
        .await?;

    match ended {
        Some(visit) => record_end(user, &visit, end).await,
        None => Ok(()),
    }
}

/// Write the end of a visit whose row is gone, unless its hour had passed and the journal already says so.
pub async fn record_end(user: &User, visit: &Visit, end: End) -> laravel::Result<()> {
    if visit.ended_at.is_some() {
        return Ok(());
    }
    // Even when it is being deleted, as long as it can be restored with its journal...
    let found = Space::query().find(visit.space_id).await?;
    let Some(space) = found.filter(|space| !space.is_being_deleted() || space.can_be_restored()) else {
        return Ok(());
    };
    let (end, at) = if visit.is_over() {
        (End::HourPassed, visit.expires_at)
    } else {
        (end, laravel::now().timestamp())
    };
    write_end(&space, user, end, at).await;

    Ok(())
}

async fn write_end(space: &Space, user: &User, end: End, at: Timestamp) {
    let details = json!({ "end": end.code() });
    journal::write(space, user, "visit.ended", details, false, at).await;
}

async fn locked(visits: db::Builder<Visit>) -> laravel::Result<Option<Visit>> {
    visits.lock_for_update().first().await
}

async fn delete(visit: &Visit) -> laravel::Result<()> {
    Visit::query().filter(Visit::id.eq(visit.id)).delete().await.map(drop)
}

fn to(user: &User, space: &Space) -> db::Builder<Visit> {
    of(user).filter(Visit::space_id.eq(space.id))
}

fn of(user: &User) -> db::Builder<Visit> {
    Visit::query().filter(Visit::user_id.eq(user.id))
}

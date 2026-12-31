//! Removing a manager, or giving them a lower role, with their agreement. After a refusal or 7 days without an answer,
//! a superadmin decides. A request ends when either of the two is no longer a manager. The one of a superadmin who
//! visits the space outlives the visit, but not their right.

use std::time::Duration;

use laravel::db::Builder;
use laravel::lang;
use laravel::mail::{self, Mailable};
use laravel::model::{create, update};
use laravel::str::Ulid;
use serde_json::{Value, json};

use super::{Changed, can_leave, give_role, locked, member, role, take_out};
use crate::actions::{journal, visits};
use crate::mail::{Answer, FromSite, ManagerAgreement, ManagerRequestAnswered, ManagerRequestDecided};
use crate::models::{Installation, ManagerChange, ManagerRequest, Membership, Role, Space, SpaceState, User};
use crate::spaces;
use crate::support::addresses::{AGREEMENT, site_url};
use crate::support::limits::{Limit, TooSoon, wait};

const TIME_TO_ANSWER: Duration = Duration::from_secs(7 * 24 * 3600);
const PER_PERSON: [Limit; 1] = [(5, 3600)];

/// Why a request isn't made, or isn't answered.
#[derive(Debug)]
pub enum Refused {
    /// The request was accepted, cancelled or decided, or it is about someone else.
    Gone,
    /// This person isn't a manager of the space, or no longer.
    NotManager,
    /// The person who asks is no longer a manager, or their visit just ended.
    NotAllowed,
    /// One leaves the space instead.
    Yourself,
    AlreadyAsked,
    LastManager,
    /// The person can still answer.
    TooEarly,
    /// The person can no longer answer.
    TooLate,
    /// The person couldn't open the space to answer.
    SpaceClosed,
    TooSoon(TooSoon),
}

impl Refused {
    /// What to tell the person who asks or answers.
    pub fn explain(&self) -> String {
        match self {
            Self::Gone => lang::get!("This request no longer waits."),
            Self::NotManager => lang::get!("This person is no longer a manager."),
            Self::NotAllowed => lang::get!("You can no longer ask this."),
            Self::Yourself => lang::get!("You can't ask this about yourself. You can leave the space."),
            Self::AlreadyAsked => lang::get!("A request already waits for this person."),
            Self::LastManager => lang::get!("The space would have no manager left. Name another one first."),
            Self::TooEarly => lang::get!("This person can still answer."),
            Self::TooLate => lang::get!("An administrator of the site now decides."),
            Self::SpaceClosed => lang::get!("The space is closed, so this person couldn't answer. Reopen it first."),
            Self::TooSoon(too_soon) => too_soon.explain(),
        }
    }
}

/// The requests of the space that wait, for the person or for a superadmin, the oldest first.
pub async fn waiting(space: &Space) -> laravel::Result<Vec<ManagerRequest>> {
    with_people(open(space))
        .order_by(ManagerRequest::created_at)
        .order_by(ManagerRequest::id)
        .get()
        .await
}

/// The requests of these spaces that a superadmin can decide, the oldest first.
pub(super) async fn to_decide(space_ids: &[Ulid]) -> laravel::Result<Vec<ManagerRequest>> {
    let waiting = with_people(ManagerRequest::query())
        .filter(ManagerRequest::space_id.is_in(space_ids) & ManagerRequest::closed_at.is_null())
        .order_by(ManagerRequest::created_at)
        .order_by(ManagerRequest::id)
        .get()
        .await?;

    Ok(waiting
        .into_iter()
        .filter(ManagerRequest::waits_for_superadmin)
        .collect())
}

/// The request about this person, even one that no longer waits.
pub async fn find(user: &User, space: &Space, id: Ulid) -> laravel::Result<Option<ManagerRequest>> {
    with_people(of(space))
        .filter(ManagerRequest::id.eq(id) & ManagerRequest::user_id.eq(user.id))
        .first()
        .await
}

/// Ask a manager to agree. They get an email, and keep their rights meanwhile.
pub async fn ask(
    by: &User,
    space: &Space,
    member_id: u64,
    change: ManagerChange,
) -> laravel::Result<Result<(), Refused>> {
    let installation = Installation::current().await?;

    let asked = locked(space, async |space| {
        // They may have agreed to a change about themselves since the page was opened...
        let is_allowed = if visits::is_under_way() {
            // Locked, so that the right can't be taken away before this request exists. The weaker lock lets another
            // superadmin ask about this one meanwhile...
            User::query().lock_for_no_key_update().find_or_fail(by.id).await?;
            visits::is_visiting(by, &space).await?
        } else {
            role(by, &space).await? == Some(Role::Manager)
        };
        if !is_allowed {
            return Ok(Err(Refused::NotAllowed));
        }
        let Some(manager) = member(&space, member_id)
            .await?
            .filter(|member| member.role == Role::Manager)
        else {
            return Ok(Err(Refused::NotManager));
        };
        if manager.user_id == by.id {
            return Ok(Err(Refused::Yourself));
        }
        // Only a visitor can ask these: a manager who asks is one more, and can't open a closed space...
        if !can_leave(&manager.user, &space).await? {
            return Ok(Err(Refused::LastManager));
        }
        if space.state == SpaceState::Closed {
            return Ok(Err(Refused::SpaceClosed));
        }
        if about(&manager.user, &space).exists().await? {
            return Ok(Err(Refused::AlreadyAsked));
        }
        let wait = time_to_wait(&manager.user, &space).await?;
        if !wait.is_zero() {
            return Ok(Err(Refused::TooSoon(TooSoon { wait })));
        }

        let request = create!(ManagerRequest {
            space_id: space.id,
            user_id: manager.user_id,
            asker_id: by.id,
            change: change,
            expires_at: laravel::now().timestamp() + TIME_TO_ANSWER
        })
        .await?;
        let email = ManagerAgreement::new(
            &space.name,
            &by.name,
            change,
            site_url(&AGREEMENT.in_space_with(&space, request.id)),
        );
        send(&manager.user, &space, &installation, email).await?;

        Ok(Ok(details_of(&manager.user, change)))
    })
    .await?;

    match asked {
        Ok(details) => journal::record(space, by, "manager_request.sent", details).await,
        Err(refused) => return Ok(Err(refused)),
    }

    Ok(Ok(()))
}

/// Cancel one's own request about this member.
pub async fn cancel(by: &User, space: &Space, member_id: u64) -> laravel::Result<Result<(), Refused>> {
    let cancelled = locked(space, async |space| {
        let Some(manager) = member(&space, member_id).await? else {
            return Ok(None);
        };
        let found = about(&manager.user, &space)
            .filter(ManagerRequest::asker_id.eq(by.id))
            .first()
            .await?;

        match found {
            Some(request) => close(request).await.map(Some),
            None => Ok(None),
        }
    })
    .await?;
    let Some(cancelled) = cancelled else {
        return Ok(Err(Refused::Gone));
    };
    journal::record(space, by, "manager_request.cancelled", details(&cancelled)).await;

    Ok(Ok(()))
}

/// Agree to a request about oneself. The change is made at once.
pub async fn accept(by: &User, space: &Space, id: Ulid) -> laravel::Result<Result<ManagerChange, Refused>> {
    let installation = Installation::current().await?;

    let accepted = locked(space, async |space| {
        let request = match to_answer(by, &space, id).await? {
            Ok(request) => request,
            Err(refused) => return Ok(Err(refused)),
        };

        settle(&space, request, Answer::Accepted, &installation).await
    })
    .await?;

    match accepted {
        Ok((request, changed)) => {
            journal::record(space, by, "manager_request.accepted", details(&request)).await;
            changed.record(space, by).await;

            Ok(Ok(request.change))
        }
        Err(refused) => Ok(Err(refused)),
    }
}

/// Refuse a request about oneself. A superadmin then decides.
pub async fn refuse(by: &User, space: &Space, id: Ulid) -> laravel::Result<Result<(), Refused>> {
    let installation = Installation::current().await?;

    let refused = locked(space, async |space| {
        let mut request = match to_answer(by, &space, id).await? {
            Ok(request) => request,
            Err(refused) => return Ok(Err(refused)),
        };
        update!(request {
            refused_at: laravel::now()
        })
        .await?;
        tell_asker(&space, &request, Answer::Refused, &installation).await?;

        Ok(Ok(details(&request)))
    })
    .await?;

    match refused {
        Ok(details) => journal::record(space, by, "manager_request.refused", details).await,
        Err(refused) => return Ok(Err(refused)),
    }

    Ok(Ok(()))
}

/// Make the change without the agreement of the person, as a superadmin.
pub async fn approve(by: &User, space: &Space, id: Ulid) -> laravel::Result<Result<(), Refused>> {
    let installation = Installation::current().await?;

    let approved = locked(space, async |space| {
        let request = match to_settle(&space, id).await? {
            Ok(request) => request,
            Err(refused) => return Ok(Err(refused)),
        };

        settle(&space, request, Answer::Approved, &installation).await
    })
    .await?;

    match approved {
        Ok((request, changed)) => {
            journal::record(space, by, "manager_request.approved", decision(&request)).await;
            changed.record(space, by).await;

            Ok(Ok(()))
        }
        Err(refused) => Ok(Err(refused)),
    }
}

/// Leave the manager in place, as a superadmin.
pub async fn reject(by: &User, space: &Space, id: Ulid) -> laravel::Result<Result<(), Refused>> {
    let installation = Installation::current().await?;

    let rejected = locked(space, async |space| {
        let request = match to_settle(&space, id).await? {
            Ok(request) => close(request).await?,
            Err(refused) => return Ok(Err(refused)),
        };
        tell_everyone(&space, &request, Answer::Rejected, &installation).await?;

        Ok(Ok(decision(&request)))
    })
    .await?;

    match rejected {
        Ok(details) => journal::record(space, by, "manager_request.rejected", details).await,
        Err(refused) => return Ok(Err(refused)),
    }

    Ok(Ok(()))
}

/// Make the 7 days of the latest request pass, and return the name of its manager. Only the development tools call it.
pub async fn expire_latest() -> laravel::Result<Option<String>> {
    let now = laravel::now().timestamp();
    let latest = with_people(ManagerRequest::query())
        .filter(ManagerRequest::closed_at.is_null() & ManagerRequest::refused_at.is_null())
        .filter(ManagerRequest::expires_at.gt(now))
        .latest(ManagerRequest::created_at)
        .order_by(ManagerRequest::id.desc())
        .first()
        .await?;
    let Some(mut request) = latest else {
        return Ok(None);
    };
    update!(request { expires_at: now }).await?;

    Ok(Some(request.user.name.clone()))
}

/// Close the open requests about someone who stops being a manager, and those that they made: nobody else could cancel
/// them. The space must be locked.
pub(super) async fn end_for(user: &User, space: &Space) -> laravel::Result<Vec<ManagerRequest>> {
    let theirs = ManagerRequest::user_id.eq(user.id) | ManagerRequest::asker_id.eq(user.id);

    close_all(open(space).filter(theirs)).await
}

async fn close_all(requests: Builder<ManagerRequest>) -> laravel::Result<Vec<ManagerRequest>> {
    let found = with_people(requests)
        .order_by(ManagerRequest::created_at)
        .order_by(ManagerRequest::id)
        .get()
        .await?;

    let mut ended = Vec::new();
    for request in found {
        ended.push(close(request).await?);
    }

    Ok(ended)
}

/// End the requests that someone made while visiting spaces, now that they are no longer a superadmin: nobody else
/// could cancel them.
pub async fn end_of_visitor(user: &User) -> laravel::Result<()> {
    let ids = ManagerRequest::query()
        .filter(ManagerRequest::asker_id.eq(user.id) & ManagerRequest::closed_at.is_null())
        .pluck(ManagerRequest::space_id)
        .await?;
    // Those of a space being deleted stay, like all that it has. If it is restored, a superadmin decides in the end...
    let spaces = Space::not_deleted().filter(Space::id.is_in(&ids)).get().await?;

    for space in spaces {
        let ended = locked(&space, async |space| {
            if role(user, &space).await? == Some(Role::Manager) {
                return Ok(Vec::new());
            }

            close_all(open(&space).filter(ManagerRequest::asker_id.eq(user.id))).await
        })
        .await?;
        record_ended(&space, user, &ended).await;
    }

    Ok(())
}

pub(super) async fn record_ended(space: &Space, by: &User, ended: &[ManagerRequest]) {
    for request in ended {
        journal::record(space, by, "manager_request.ended", details(request)).await;
    }
}

fn details(request: &ManagerRequest) -> Value {
    details_of(&request.user, request.change)
}

fn details_of(user: &User, change: ManagerChange) -> Value {
    json!({ "name": user.name, "email": user.email, "change": change })
}

/// The details of a request that a superadmin decided, with why it was theirs to decide.
fn decision(request: &ManagerRequest) -> Value {
    let mut details = details(request);
    details["after"] = json!(if request.refused_at.is_some() {
        "refusal"
    } else {
        "silence"
    });

    details
}

/// The open request that this person can answer. The space must be locked.
async fn to_answer(user: &User, space: &Space, id: Ulid) -> laravel::Result<Result<ManagerRequest, Refused>> {
    let found = about(user, space).filter(ManagerRequest::id.eq(id)).first().await?;

    Ok(match found {
        Some(request) if request.waits_for_superadmin() => Err(Refused::TooLate),
        Some(request) => Ok(request),
        None => Err(Refused::Gone),
    })
}

/// The open request that a superadmin can decide. The space must be locked.
async fn to_settle(space: &Space, id: Ulid) -> laravel::Result<Result<ManagerRequest, Refused>> {
    let found = with_people(open(space))
        .filter(ManagerRequest::id.eq(id))
        .first()
        .await?;

    Ok(match found {
        Some(request) if request.waits_for_superadmin() => Ok(request),
        Some(_) => Err(Refused::TooEarly),
        None => Err(Refused::Gone),
    })
}

/// Make the change that was asked for, close the request and tell both people. The space must be locked.
async fn settle(
    space: &Space,
    request: ManagerRequest,
    answer: Answer,
    installation: &Installation,
) -> laravel::Result<Result<(ManagerRequest, Changed), Refused>> {
    let manager = Membership::query()
        .filter(Membership::space_id.eq(space.id) & Membership::user_id.eq(request.user_id))
        .filter(Membership::role.eq(Role::Manager))
        .with(Membership::user)
        .first()
        .await?;
    let Some(manager) = manager else {
        return Ok(Err(Refused::NotManager));
    };
    if !can_leave(&request.user, space).await? {
        return Ok(Err(Refused::LastManager));
    }

    let request = close(request).await?;
    let changed = match request.change.role() {
        Some(role) => give_role(space, manager, role).await?,
        None => take_out(space, manager).await?,
    };
    tell_everyone(space, &request, answer, installation).await?;

    Ok(Ok((request, changed)))
}

async fn tell_everyone(
    space: &Space,
    request: &ManagerRequest,
    answer: Answer,
    installation: &Installation,
) -> laravel::Result<()> {
    let email = ManagerRequestDecided::new(&space.name, &request.asker.name, request.change, answer);
    send(&request.user, space, installation, email).await?;

    tell_asker(space, request, answer, installation).await
}

async fn tell_asker(
    space: &Space,
    request: &ManagerRequest,
    answer: Answer,
    installation: &Installation,
) -> laravel::Result<()> {
    let email = ManagerRequestAnswered::new(&space.name, &request.user.name, request.change, answer);

    send(&request.asker, space, installation, email).await
}

async fn send<M: Mailable>(to: &User, space: &Space, installation: &Installation, email: M) -> laravel::Result<()> {
    spaces::name_in_jobs(space);
    mail::to(to)
        .locale(space.language.code())
        .queue(FromSite::new(email, installation))
        .await
        .map(drop)
}

async fn close(mut request: ManagerRequest) -> laravel::Result<ManagerRequest> {
    update!(request {
        closed_at: laravel::now()
    })
    .await?;

    Ok(request)
}

/// One could otherwise fill someone's mailbox by asking and cancelling.
async fn time_to_wait(user: &User, space: &Space) -> laravel::Result<Duration> {
    let times = of(space)
        .filter(ManagerRequest::user_id.eq(user.id))
        .latest(ManagerRequest::created_at)
        .limit(PER_PERSON[0].0 as u64)
        .pluck(ManagerRequest::created_at)
        .await?;

    Ok(wait(&times, &PER_PERSON))
}

fn of(space: &Space) -> Builder<ManagerRequest> {
    ManagerRequest::query().filter(ManagerRequest::space_id.eq(space.id))
}

fn open(space: &Space) -> Builder<ManagerRequest> {
    of(space).filter(ManagerRequest::closed_at.is_null())
}

/// The open request about this person.
fn about(user: &User, space: &Space) -> Builder<ManagerRequest> {
    with_people(open(space)).filter(ManagerRequest::user_id.eq(user.id))
}

fn with_people(requests: Builder<ManagerRequest>) -> Builder<ManagerRequest> {
    requests.with(ManagerRequest::user).with(ManagerRequest::asker)
}

//! Inviting people to a space by email. Each sending is a new invitation, which closes the previous one: its link stops
//! working, and the invitations count the sendings.

use std::time::Duration;

use laravel::db::Builder;
use laravel::lang;
use laravel::mail;
use laravel::model::{create, update};
use laravel::str::Ulid;
use laravel::time::ToSpan;
use serde_json::json;

use super::{add, locked, role};
use crate::actions::{journal, sessions};
use crate::jobs::SendInvitation;
use crate::mail::{FirstManagerInvitation, FromSite, SpaceInvitation};
use crate::models::{EmailChange, Installation, Invitation, Membership, Role, Space, SpaceState, User};
use crate::spaces;
use crate::support::addresses::{INVITATION, site_url};
use crate::support::limits::{Limit, TooSoon, wait};
use crate::support::tokens;

const VALIDITY: Duration = Duration::from_secs(7 * 24 * 3600);
const PER_ADDRESS: [Limit; 1] = [(5, 3600)];
const PER_SPACE: [Limit; 1] = [(30, 3600)];

/// Why an invitation isn't sent.
#[derive(Debug)]
pub enum Refused {
    /// The space has no such invitation, or it was accepted, cancelled or replaced.
    Gone,
    AlreadyMember,
    SpaceClosed,
    /// The managers invite the others.
    HasManager,
    TooSoon(TooSoon),
}

impl Refused {
    /// What to tell the person who invites.
    pub fn explain(&self) -> String {
        match self {
            Self::Gone => lang::get!("This invitation no longer waits."),
            Self::AlreadyMember => lang::get!("This person is already a member of the space."),
            Self::SpaceClosed => lang::get!("The space is closed. Reopen it to send invitations."),
            Self::HasManager => lang::get!("The space has a manager, who can invite the others."),
            Self::TooSoon(too_soon) => too_soon.explain(),
        }
    }
}

/// The open invitations of the space, the expired ones too.
pub async fn waiting(space: &Space) -> laravel::Result<Vec<Invitation>> {
    open(space).order_by(Invitation::email).get().await
}

/// The open invitations of the managers of these spaces.
pub(super) async fn of_managers(space_ids: &[Ulid]) -> laravel::Result<Vec<Invitation>> {
    Invitation::query()
        .filter(Invitation::space_id.is_in(space_ids) & Invitation::closed_at.is_null())
        .filter(Invitation::role.eq(Role::Manager))
        .get()
        .await
}

/// Invite someone, in place of the invitation that this address already had.
pub async fn invite(by: &User, space: &Space, email: &str, role: Role) -> laravel::Result<Result<Invitation, Refused>> {
    let email = email.to_lowercase();
    let invited = locked(space, async |space| renew(by, &space, &email, role).await).await?;

    announced(by, space, invited, "invitation.sent").await
}

/// Invite the first manager, in place of anyone else who waited: a superadmin may have mistyped the address.
pub async fn invite_first_manager(
    by: &User,
    space: &Space,
    email: &str,
) -> laravel::Result<Result<Invitation, Refused>> {
    let email = email.to_lowercase();
    let invited = locked(space, async |space| {
        if has_manager(&space).await? {
            return Ok(Err(Refused::HasManager));
        }

        let invited = renew(by, &space, &email, Role::Manager).await?;
        if let Ok(invitation) = &invited {
            close(open(&space).filter(Invitation::id.ne(invitation.id))).await?;
        }

        Ok(invited)
    })
    .await?;

    announced(by, space, invited, "invitation.sent").await
}

/// Send an invitation again, with a new link.
pub async fn send_again(by: &User, space: &Space, id: Ulid) -> laravel::Result<Result<Invitation, Refused>> {
    let invited = locked(space, async |space| {
        let Some(previous) = open(&space).filter(Invitation::id.eq(id)).first().await? else {
            return Ok(Err(Refused::Gone));
        };

        renew(by, &space, &previous.email, previous.role).await
    })
    .await?;

    announced(by, space, invited, "invitation.sent_again").await
}

pub async fn cancel(by: &User, space: &Space, id: Ulid) -> laravel::Result<Result<(), Refused>> {
    let cancelled = locked(space, async |space| {
        let Some(mut invitation) = open(&space).filter(Invitation::id.eq(id)).first().await? else {
            return Ok(None);
        };
        update!(invitation {
            closed_at: laravel::now()
        })
        .await?;

        Ok(Some(invitation))
    })
    .await?;
    let Some(cancelled) = cancelled else {
        return Ok(Err(Refused::Gone));
    };
    journal::record(space, by, "invitation.cancelled", details(&cancelled)).await;

    Ok(Ok(()))
}

/// Make the latest invitation of the installation expire, and return its address. Only the development tools call it.
pub async fn expire_latest() -> laravel::Result<Option<String>> {
    let now = laravel::now().timestamp();
    let latest = Invitation::query()
        .filter(Invitation::closed_at.is_null() & Invitation::expires_at.gt(now))
        .latest(Invitation::created_at)
        .order_by(Invitation::id.desc())
        .first()
        .await?;
    let Some(mut invitation) = latest else {
        return Ok(None);
    };
    update!(invitation { expires_at: now }).await?;

    Ok(Some(invitation.email))
}

/// Record the invitation of the first manager of a new space, in the transaction that creates it. Once it is committed,
/// call `announce`.
pub async fn prepare_first_manager(by: &User, space: &Space, email: &str) -> laravel::Result<Invitation> {
    record(by, space, &email.to_lowercase(), Role::Manager).await
}

/// Send an invitation, and write it in the journal of the space.
pub async fn announce(by: &User, space: &Space, invitation: &Invitation, action: &str) -> laravel::Result<()> {
    journal::record(space, by, action, details(invitation)).await;

    // The email that this job queues then names the space too...
    spaces::name_in_jobs(space);
    SendInvitation {
        invitation_id: invitation.id,
    }
    .dispatch()
    .await
    .map(drop)
}

/// Create the link of an invitation, and send it in the language of the space.
pub async fn send(id: Ulid) -> laravel::Result<()> {
    let Some(invitation) = Invitation::find(id).await? else {
        return Ok(());
    };
    let Some(space) = Space::not_deleted().find(invitation.space_id).await? else {
        return Ok(());
    };
    let installation = Installation::current().await?;

    locked(&space, async |space| {
        let found = open(&space).filter(Invitation::id.eq(id)).first().await?;
        let Some(mut invitation) = found.filter(|_| space.state == SpaceState::Open) else {
            return Ok(());
        };

        let token = tokens::new();
        update!(invitation {
            token_hash: tokens::hash(&token)
        })
        .await?;
        let url = site_url(&format!("{INVITATION}?token={token}"));
        let space_url = site_url(&format!("/{}", space.address));
        let inviter = inviter(&invitation, &installation).await?;
        let to = mail::to(&invitation.email).locale(space.language.code());

        // Only a superadmin invites a manager to a space that has none...
        if invitation.role == Role::Manager && !has_manager(&space).await? {
            let email = FirstManagerInvitation::new(&space.name, space_url, inviter, url);
            to.queue(FromSite::new(email, &installation)).await.map(drop)
        } else {
            let email = SpaceInvitation::new(&space.name, space_url, inviter, invitation.role, url);
            to.queue(FromSite::new(email, &installation)).await.map(drop)
        }
    })
    .await
}

/// An invitation whose link works, unless its space is closed.
pub struct Opened {
    pub invitation: Invitation,
    pub space: Space,
    pub inviter: String,
}

impl Opened {
    /// Whether a page left open is about this invitation, rather than another one opened since.
    pub fn is(&self, id: &str) -> bool {
        self.invitation.id.to_string() == id
    }
}

/// The invitation whose token has this hash.
pub async fn find(hash: &str) -> laravel::Result<Option<Opened>> {
    let found = Invitation::query()
        .filter(Invitation::token_hash.eq(hash) & Invitation::closed_at.is_null())
        .first()
        .await?;
    let Some(invitation) = found.filter(|invitation| !invitation.is_expired()) else {
        return Ok(None);
    };
    let Some(space) = Space::not_deleted().find(invitation.space_id).await? else {
        return Ok(None);
    };
    let inviter = inviter(&invitation, &Installation::current().await?).await?;

    Ok(Some(Opened {
        invitation,
        space,
        inviter,
    }))
}

/// Whether nobody can create an account with this address for now: someone just left it, and may take it back.
pub async fn is_reserved(email: &str) -> laravel::Result<bool> {
    EmailChange::reserves(email, None).await
}

/// Why accepting did nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotAccepted {
    /// The link doesn't work, or the invitation is for someone else.
    Invalid,
    SpaceClosed,
    AddressReserved,
    /// The address has an account, which the link alone never opens.
    SignInFirst,
}

/// Accept an invitation with the account of its address. A member keeps their role.
pub async fn accept(user: &User, hash: &str) -> laravel::Result<Result<(Space, User), NotAccepted>> {
    join(hash, async |invitation| {
        let user = sessions::still_signed_in(user).await?;

        Ok(if user.email == invitation.email {
            Ok(user)
        } else {
            Err(NotAccepted::Invalid)
        })
    })
    .await
}

/// Accept an invitation without an account: this creates it. Receiving the link proves that the address is theirs.
pub async fn accept_as_new(name: &str, hash: &str) -> laravel::Result<Result<(Space, User), NotAccepted>> {
    join(hash, async |invitation| {
        let email = &invitation.email;
        User::lock_address(email).await?;
        if User::find_by_email(email).await?.is_some() {
            return Ok(Err(NotAccepted::SignInFirst));
        }
        if is_reserved(email).await? {
            return Ok(Err(NotAccepted::AddressReserved));
        }

        create!(User {
            name: name,
            email: email
        })
        .await
        .map(Ok)
    })
    .await
}

/// Use an invitation once, for the account that `account` gives.
async fn join(
    hash: &str,
    account: impl AsyncFnOnce(&Invitation) -> laravel::Result<Result<User, NotAccepted>>,
) -> laravel::Result<Result<(Space, User), NotAccepted>> {
    let Some(opened) = find(hash).await? else {
        return Ok(Err(NotAccepted::Invalid));
    };

    let accepted = locked(&opened.space, async |space| {
        // Read again, now that nobody else can use it...
        let Some(Opened { mut invitation, .. }) = find(hash).await? else {
            return Ok(Err(NotAccepted::Invalid));
        };
        if space.state == SpaceState::Closed {
            return Ok(Err(NotAccepted::SpaceClosed));
        }
        let user = match account(&invitation).await? {
            Ok(user) => user,
            Err(refused) => return Ok(Err(refused)),
        };

        update!(invitation {
            closed_at: laravel::now()
        })
        .await?;
        let is_new = role(&user, &space).await?.is_none();
        if is_new {
            add(&user, &space, invitation.role).await?;
        }

        Ok(Ok((space, user, is_new.then(|| details(&invitation)))))
    })
    .await?;

    let (space, user, joined) = match accepted {
        Ok(accepted) => accepted,
        Err(refused) => return Ok(Err(refused)),
    };
    if let Some(details) = joined {
        journal::record(&space, &user, "member.joined", details).await;
    }

    Ok(Ok((space, user)))
}

/// Close the open invitation of the address, and record a new one. The space must be locked.
async fn renew(by: &User, space: &Space, email: &str, role: Role) -> laravel::Result<Result<Invitation, Refused>> {
    if space.state == SpaceState::Closed {
        return Ok(Err(Refused::SpaceClosed));
    }
    if let Some(user) = User::find_by_email(email).await?
        && super::role(&user, space).await?.is_some()
    {
        return Ok(Err(Refused::AlreadyMember));
    }

    let wait = time_to_wait(space, email).await?;
    if !wait.is_zero() {
        return Ok(Err(Refused::TooSoon(TooSoon { wait })));
    }

    of(space)
        .filter(Invitation::closed_at.lt(laravel::now().timestamp() - 24.hours()))
        .delete()
        .await?;
    close_for(space, email).await?;

    record(by, space, email, role).await.map(Ok)
}

/// Counted in this space only: a wait must not tell that another one invites the same person.
async fn time_to_wait(space: &Space, email: &str) -> laravel::Result<Duration> {
    let to_address = of(space)
        .filter(Invitation::email.eq(email))
        .latest(Invitation::created_at)
        .limit(5)
        .pluck(Invitation::created_at)
        .await?;
    let from_space = of(space)
        .latest(Invitation::created_at)
        .limit(30)
        .pluck(Invitation::created_at)
        .await?;

    Ok(wait(&to_address, &PER_ADDRESS).max(wait(&from_space, &PER_SPACE)))
}

async fn record(by: &User, space: &Space, email: &str, role: Role) -> laravel::Result<Invitation> {
    create!(Invitation {
        space_id: space.id,
        email: email,
        role: role,
        invited_by: by.id,
        expires_at: laravel::now().timestamp() + VALIDITY
    })
    .await
}

async fn announced(
    by: &User,
    space: &Space,
    invited: Result<Invitation, Refused>,
    action: &str,
) -> laravel::Result<Result<Invitation, Refused>> {
    if let Ok(invitation) = &invited {
        announce(by, space, invitation, action).await?;
    }

    Ok(invited)
}

/// Close the open invitation of an address, and return it. The space must be locked.
pub(super) async fn close_for(space: &Space, email: &str) -> laravel::Result<Option<Invitation>> {
    let found = open(space).filter(Invitation::email.eq(email)).first().await?;
    let Some(mut invitation) = found else {
        return Ok(None);
    };
    update!(invitation {
        closed_at: laravel::now()
    })
    .await?;

    Ok(Some(invitation))
}

async fn close(invitations: Builder<Invitation>) -> laravel::Result<()> {
    invitations.update().closed_at(laravel::now()).await.map(drop)
}

async fn has_manager(space: &Space) -> laravel::Result<bool> {
    Membership::query()
        .filter(Membership::space_id.eq(space.id) & Membership::role.eq(Role::Manager))
        .exists()
        .await
}

/// Who invites: the main site, once their account is gone.
async fn inviter(invitation: &Invitation, installation: &Installation) -> laravel::Result<String> {
    let user = match invitation.invited_by {
        Some(id) => User::find(id).await?,
        None => None,
    };

    Ok(user.map_or_else(|| installation.name.clone(), |user| user.name))
}

pub(super) fn details(invitation: &Invitation) -> serde_json::Value {
    json!({ "email": invitation.email, "role": invitation.role })
}

fn of(space: &Space) -> Builder<Invitation> {
    Invitation::query().filter(Invitation::space_id.eq(space.id))
}

fn open(space: &Space) -> Builder<Invitation> {
    of(space).filter(Invitation::closed_at.is_null())
}

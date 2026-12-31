//! Deleting a space: it disappears at once, can be restored for 30 days, then is erased with all its data.

use laravel::model::update;
use laravel::{db, mail};
use serde_json::json;

use crate::actions::{journal, memberships};
use crate::mail::{FromSite, SpaceDeleted, SpaceRestored};
use crate::models::{Installation, Space, SpaceState, User};
use crate::support::{addresses, dates};

/// The name typed isn't the name of the space.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WrongName;

/// Hide the space from everyone, and tell its managers when its data will be erased.
pub async fn delete(by: &User, space: &Space, name: &str) -> laravel::Result<Result<(), WrongName>> {
    let installation = Installation::current().await?;

    let deleted = db::connection("postgres")?
        .transaction(async |_| {
            let mut space = Space::query().lock_for_update().find_or_fail(space.id).await?;
            if name != space.name.trim() {
                return Ok(Err(WrongName));
            }
            // Done twice, or by two people at once, it keeps its date...
            if space.is_being_deleted() {
                return Ok(Ok(false));
            }

            let erase_at = laravel::now().timestamp() + Space::TIME_TO_RESTORE;
            update!(space { erase_at: erase_at }).await?;
            let date = dates::long(erase_at, space.language);
            for manager in memberships::managers(&space).await? {
                mail::to(&manager)
                    .locale(space.language.code())
                    .queue(FromSite::new(SpaceDeleted::new(&space.name, &date), &installation))
                    .await?;
            }

            Ok(Ok(true))
        })
        .await?;

    match deleted {
        Ok(true) => journal::record(space, by, "space.deleted", json!({})).await,
        Ok(false) => {}
        Err(wrong) => return Ok(Err(wrong)),
    }

    Ok(Ok(()))
}

/// Give the space back as it was, open or closed. Return `false` once its date has passed: its data may be half erased.
pub async fn restore(by: &User, space: &Space) -> laravel::Result<bool> {
    let installation = Installation::current().await?;

    let restored = db::connection("postgres")?
        .transaction(async |_| {
            let mut space = Space::query().lock_for_update().find_or_fail(space.id).await?;
            if !space.is_being_deleted() {
                return Ok(None);
            }
            if !space.can_be_restored() {
                return Ok(Some(false));
            }

            update!(space { erase_at: None }).await?;
            let url = addresses::of_space(&space);
            let is_closed = space.state == SpaceState::Closed;
            for manager in memberships::managers(&space).await? {
                mail::to(&manager)
                    .locale(space.language.code())
                    .queue(FromSite::new(
                        SpaceRestored::new(&space.name, &url, is_closed),
                        &installation,
                    ))
                    .await?;
            }

            Ok(Some(true))
        })
        .await?;

    if restored == Some(true) {
        journal::record(space, by, "space.restored", json!({})).await;
    }

    Ok(restored != Some(false))
}

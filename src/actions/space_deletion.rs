//! Deleting a space: it disappears at once, can be restored for 30 days, then is erased with all its data.

use laravel::model::update;
use laravel::{db, mail};
use serde_json::json;
use tenancy::prelude::*;

use crate::actions::{journal, memberships};
use crate::mail::{FromSite, SpaceDeleted, SpaceRestored};
use crate::models::{Installation, Space, SpaceState, User};
use crate::spaces;
use crate::support::addresses::site_url;
use crate::support::dates;

/// The name typed isn't the name of the space.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WrongName;

/// Hide the space from everyone, and tell its managers when its data will be erased.
pub async fn delete(by: &User, space: &Space, name: &str) -> laravel::Result<Result<(), WrongName>> {
    let installation = Installation::current().await?;

    let deleted = db::connection("postgres")?
        .transaction(async |_| {
            let mut space = Space::query().lock_for_update().find_or_fail(space.id).await?;
            // The page shows a single space where the name has several...
            if !name.split_whitespace().eq(space.name.split_whitespace()) {
                return Ok(Err(WrongName));
            }
            // Done twice, or by two people at once, it keeps its date...
            if space.is_being_deleted() {
                return Ok(Ok(false));
            }

            spaces::name_in_jobs(&space);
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

            spaces::name_in_jobs(&space);
            update!(space { erase_at: None }).await?;
            let url = site_url(&format!("/{}", space.address));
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

/// How many spaces an erasure went through.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Erasure {
    pub erased: usize,
    pub failed: usize,
}

/// Erase the spaces whose date has passed. One that fails is reported, and stays for the next run.
pub async fn erase_due() -> laravel::Result<Erasure> {
    let due = Space::query()
        .filter(Space::erase_at.le(laravel::now().timestamp()))
        .order_by(Space::erase_at)
        .get()
        .await?;

    let mut erasure = Erasure::default();
    for space in due {
        let id = space.id;
        match erase(space).await {
            Ok(true) => {
                tracing::info!(space = %id, "erased a space");
                erasure.erased += 1;
            }
            Ok(false) => {}
            Err(error) => {
                laravel::report(error.context(format!("the space {id} couldn't be erased")));
                erasure.failed += 1;
            }
        }
    }

    Ok(erasure)
}

/// Erase everything that the space has. The space itself goes last, so that an erasure that stops halfway starts again.
///
/// Return `false`, and keep the space, when it is no longer due: someone just restored it.
pub async fn erase(space: Space) -> laravel::Result<bool> {
    // Read again, once any restoration under way is done. No other can start: its date has passed...
    let found = db::connection("postgres")?
        .transaction(async |_| Space::query().lock_for_update().find(space.id).await)
        .await?;
    let Some(space) = found.filter(|space| space.is_being_deleted() && !space.can_be_restored()) else {
        return Ok(false);
    };

    // `run` would panic if the space can't be opened, and stop the erasure of the others...
    space
        .try_run(async {
            spaces::delete_files().await?;
            spaces::clear_cache().await
        })
        .await??;
    forget_jobs(&space).await?;
    // With shared tables, this deletes the rows of the space from each of them...
    space.drop_database().await?;

    // Its memberships go with it...
    space.delete().await?;

    Ok(true)
}

/// Delete the queued and failed jobs of the space. They name it by its ID, even the encrypted emails: see
/// `spaces::name_in_jobs`.
async fn forget_jobs(space: &Space) -> laravel::Result<()> {
    let id = space.id.to_string();

    db::connection("postgres")?
        .transaction(async |tx| {
            tx.query("DELETE FROM jobs WHERE strpos(payload, $1) > 0")
                .bind(&id)
                .delete()
                .await?;
            tx.query("DELETE FROM failed_jobs WHERE strpos(payload, $1) > 0 OR strpos(error, $1) > 0")
                .bind(&id)
                .delete()
                .await?;
            tx.query(
                "WITH batches AS (
                     DELETE FROM job_batches WHERE strpos(concat(name, options), $1) > 0 RETURNING id
                 )
                 DELETE FROM job_batch_jobs WHERE batch_id IN (SELECT id FROM batches)",
            )
            .bind(&id)
            .delete()
            .await
            .map(drop)
        })
        .await
}

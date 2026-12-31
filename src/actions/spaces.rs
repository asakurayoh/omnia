//! Creating and changing spaces, from the administration.

use laravel::db;
use laravel::model::{create, update};
use serde_json::{Map, Value, json};

use crate::actions::journal;
use crate::actions::memberships::invitations;
use crate::config::tenancy::is_reserved;
use crate::models::{Space, SpaceState, User};
use crate::support::locale::Locale;

/// What a superadmin chooses for a space.
#[derive(Clone, Debug)]
pub struct Choices {
    pub name: String,
    pub address: String,
    pub language: Locale,
}

/// Why a space can't have an address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    Reserved,
    Taken,
}

/// Create a space, and invite its first manager.
pub async fn create(by: &User, choices: Choices, manager_email: &str) -> laravel::Result<Result<Space, Refused>> {
    if is_reserved(&choices.address) {
        return Ok(Err(Refused::Reserved));
    }
    let Choices {
        name,
        address,
        language,
    } = choices;
    let details = json!({ "name": name, "address": address, "language": language });

    let created = db::connection("postgres")?
        .transaction(async |_| {
            let space = create!(Space {
                name: name,
                address: address,
                language: language
            })
            .await?;
            let invitation = invitations::prepare_first_manager(by, &space, manager_email).await?;

            Ok((space, invitation))
        })
        .await;
    let Some((space, invitation)) = unless_taken(created)? else {
        return Ok(Err(Refused::Taken));
    };
    journal::record(&space, by, "space.created", details).await;
    invitations::announce(by, &space, &invitation, "invitation.sent").await?;

    Ok(Ok(space))
}

pub async fn change(by: &User, space: &Space, choices: Choices) -> laravel::Result<Result<(), Refused>> {
    // A word reserved later must not lock the space that already has it...
    if choices.address != space.address && is_reserved(&choices.address) {
        return Ok(Err(Refused::Reserved));
    }
    let Choices {
        name,
        address,
        language,
    } = choices;

    let changed = db::connection("postgres")?
        .transaction(async |_| {
            let mut space = Space::not_deleted().lock_for_update().find_or_fail(space.id).await?;
            let details = changes([
                ("name", json!(space.name), json!(name)),
                ("address", json!(space.address), json!(address)),
                ("language", json!(space.language), json!(language)),
            ]);
            update!(space {
                name: name,
                address: address,
                language: language
            })
            .await?;

            Ok(details)
        })
        .await;
    let Some(details) = unless_taken(changed)? else {
        return Ok(Err(Refused::Taken));
    };
    if !details.is_empty() {
        journal::record(space, by, "space.changed", details.into()).await;
    }

    Ok(Ok(()))
}

/// Close the space to its members. It keeps its data.
pub async fn close(by: &User, space: &Space) -> laravel::Result<()> {
    switch(by, space, SpaceState::Closed, "space.closed").await
}

pub async fn reopen(by: &User, space: &Space) -> laravel::Result<()> {
    switch(by, space, SpaceState::Open, "space.reopened").await
}

async fn switch(by: &User, space: &Space, state: SpaceState, action: &str) -> laravel::Result<()> {
    let space = Space::not_deleted().find_or_fail(space.id).await?;
    let switched = Space::not_deleted()
        .filter(Space::id.eq(space.id) & Space::state.ne(state))
        .update()
        .state(state)
        .await?;
    // Done twice, or by two people at once, it is written once...
    if switched > 0 {
        journal::record(&space, by, action, json!({})).await;
    }

    Ok(())
}

/// The value, or `None` when another space has the address. Only the database can tell, even at the same moment.
fn unless_taken<T>(result: laravel::Result<T>) -> laravel::Result<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(error) if db::is_unique_violation(&error) => Ok(None),
        Err(error) => Err(error),
    }
}

/// What differs, with the value before and after.
fn changes<const N: usize>(fields: [(&str, Value, Value); N]) -> Map<String, Value> {
    fields
        .into_iter()
        .filter(|(_, from, to)| from != to)
        .map(|(field, from, to)| (field.to_owned(), json!({ "from": from, "to": to })))
        .collect()
}

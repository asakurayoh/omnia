use std::time::Duration;

use laravel::db::Builder;
use laravel::model::{Changes, Draft, Faker, Hooks, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::{self, Ulid};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use tenancy::Tenantable;

use crate::config::tenancy::is_reserved;
use crate::support::locale::Locale;

/// A family, a club or anyone else whose data stays apart from everyone else's.
///
/// Its `id` is written in every row of the space, so it never changes. Its `address` may.
#[model(connection = "postgres", hooks)]
pub struct Space {
    pub id: Ulid,
    pub address: String,
    pub name: String,
    pub language: Locale,
    /// Whether a manager chose the language. Until then, it is the choice of the superadmin who created the space.
    #[default]
    pub language_confirmed: bool,
    #[default]
    pub state: SpaceState,
    /// When its data will be erased, for a space being deleted. Its state stays, for the day it is restored.
    pub erase_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SpaceState {
    Open,
    Closed,
}

impl Space {
    pub const TIME_TO_RESTORE: Duration = Duration::from_secs(30 * 24 * 3600);

    /// The spaces that can be opened or changed: one being deleted can only be restored.
    pub fn not_deleted() -> Builder<Self> {
        Self::query().filter(Self::erase_at.is_null())
    }

    /// The path of its home page.
    pub fn path(&self) -> String {
        format!("/{}", self.address)
    }

    pub fn is_being_deleted(&self) -> bool {
        self.erase_at.is_some()
    }

    /// Until its date. After that, the erasure may have begun.
    pub fn can_be_restored(&self) -> bool {
        self.erase_at
            .is_some_and(|erase_at| laravel::now().timestamp() < erase_at)
    }
}

impl Tenantable for Space {
    fn tenant_key(&self) -> String {
        self.id.to_string()
    }

    /// A closed space too: `enter_space` tells its members that it is closed. Not a space being deleted, which nobody
    /// may open.
    async fn find_by_path(address: &str) -> laravel::Result<Option<Self>> {
        Space::not_deleted().filter(Space::address.eq(address)).first().await
    }
}

impl Hooks for Space {
    async fn creating(space: &mut Draft<Self>) -> laravel::Result<()> {
        space
            .get(Space::address)
            .map_or(Ok(()), |address| refuse_reserved(address))
    }

    async fn updating(&mut self, changes: &Changes<Self>) -> laravel::Result<()> {
        // A word reserved later must not lock the space that already has it...
        if changes.has(Space::address) {
            refuse_reserved(&self.address)?;
        }

        Ok(())
    }
}

fn refuse_reserved(address: &str) -> laravel::Result<()> {
    if is_reserved(address) {
        return Err(laravel::Error::msg(format!(
            "`{address}` is reserved: a space can't have it as its address"
        )));
    }

    Ok(())
}

#[factory(Space)]
pub struct SpaceFactory;

impl SpaceFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Space> {
        create!(Space {
            address: str::ulid().to_string(),
            name: fake.company(),
            language: Locale::Fr,
            language_confirmed: true,
        })
    }

    /// As a superadmin creates it: no manager came yet.
    pub fn unconfirmed(self) -> Self {
        self.state(|space, _| space.language_confirmed(false))
    }

    pub fn closed(self) -> Self {
        self.state(|space, _| space.state(SpaceState::Closed))
    }

    pub fn being_deleted(self) -> Self {
        self.state(|space, _| space.erase_at(laravel::now().timestamp() + Space::TIME_TO_RESTORE))
    }
}

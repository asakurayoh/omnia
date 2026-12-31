use laravel::model::{Changes, Draft, Faker, Hooks, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::{self, Ulid};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use tenancy::Tenantable;

/// A family, a club or anyone else whose data stays apart from everyone else's.
///
/// Its `id` is written in every row of the space, so it never changes. Its `address` may.
#[model(connection = "postgres", hooks)]
pub struct Space {
    pub id: Ulid,
    pub address: String,
    pub name: String,
    pub language: Language,
    #[default]
    pub state: SpaceState,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    Fr,
    En,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SpaceState {
    Open,
    Closed,
}

impl Tenantable for Space {
    fn tenant_key(&self) -> String {
        self.id.to_string()
    }

    async fn find_by_path(address: &str) -> laravel::Result<Option<Self>> {
        Space::query()
            .filter(Space::address.eq(address) & Space::state.eq(SpaceState::Open))
            .first()
            .await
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
    if tenancy::is_reserved(address) {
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
            language: Language::Fr,
        })
    }

    pub fn closed(self) -> Self {
        self.state(|space, _| space.state(SpaceState::Closed))
    }
}

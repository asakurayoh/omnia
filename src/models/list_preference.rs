use laravel::model::{BelongsTo, model, row};
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};

use crate::models::{SortDirection, SortOrder, TypeProperty, User};

/// A list that a user sorts on its own, and that has views of its own, but for `Collection`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum List {
    /// The items of every type.
    Collection,
    /// The items of one type.
    Items(Ulid),
    /// The entities of one type.
    Entities(Ulid),
}

impl List {
    /// The list of the type that a form names, or that of every item without any.
    pub fn of_type(item_type: Option<Ulid>, entity_type: Option<Ulid>) -> laravel::Result<Self> {
        match (item_type, entity_type) {
            (None, None) => Ok(Self::Collection),
            (Some(id), None) => Ok(Self::Items(id)),
            (None, Some(id)) => Ok(Self::Entities(id)),
            (Some(_), Some(_)) => invalid!("entity_type_id" => "errors.invalid"),
        }
    }

    /// The keys of its type, of items then of entities.
    pub fn keys(self) -> (Option<Ulid>, Option<Ulid>) {
        match self {
            Self::Collection => (None, None),
            Self::Items(item_type) => (Some(item_type), None),
            Self::Entities(entity_type) => (None, Some(entity_type)),
        }
    }

    /// The order it has until the user chooses one.
    pub fn default_order(self) -> SortOrder {
        match self {
            Self::Collection | Self::Items(_) => SortOrder::newest(),
            Self::Entities(_) => SortOrder::title(),
        }
    }
}

/// How a list of items shows them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ListDisplay {
    /// As cards, with their properties.
    #[default]
    List,
    /// As a grid of images.
    Grid,
}

/// What a user chose last on one of their lists, whatever the device: one row for each list, without any type for the
/// items of every type.
#[model]
pub struct ListPreference {
    pub id: Ulid,
    pub user_id: u64,
    pub item_type_id: Option<Ulid>,
    pub entity_type_id: Option<Ulid>,
    /// `title`, `created` or the id of a property, which may be gone since. Without an order of their own, neither this
    /// nor `direction`.
    pub sort: Option<String>,
    pub direction: Option<SortDirection>,
    /// Always `List` for entities, which have no grid.
    pub display: ListDisplay,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl ListPreference {
    /// What the user chose for the list, if anything.
    async fn of(user: &User, list: List) -> laravel::Result<Option<Self>> {
        let (item_type, entity_type) = list.keys();

        Self::query()
            .filter(Self::user_id.eq(user.id))
            .filter(Self::item_type_id.eq(item_type))
            .filter(Self::entity_type_id.eq(entity_type))
            .first()
            .await
    }

    /// The order that the user chose for the list, whose type has these `properties`, or else its default one, as when
    /// the list is no longer sorted by what they chose.
    pub async fn order(user: &User, list: List, properties: &[impl TypeProperty]) -> laravel::Result<SortOrder> {
        Ok(Self::order_and_display(user, list, properties).await?.0)
    }

    /// The same, with how the user chose to see the list.
    pub async fn order_and_display(
        user: &User,
        list: List,
        properties: &[impl TypeProperty],
    ) -> laravel::Result<(SortOrder, ListDisplay)> {
        let Some(chosen) = Self::of(user, list).await? else {
            return Ok((list.default_order(), ListDisplay::default()));
        };
        let order = chosen
            .sort
            .zip(chosen.direction)
            .and_then(|(sort, direction)| SortOrder::remembered(&sort, direction, properties))
            .unwrap_or_else(|| list.default_order());

        Ok((order, chosen.display))
    }

    /// Remember the `order` that the user chose for the list.
    pub async fn remember_order(user: &User, list: List, order: &SortOrder) -> laravel::Result<()> {
        let (item_type_id, entity_type_id) = list.keys();
        let (sort, direction) = order.stored();
        let chosen = row!([Self {
            user_id: user.id,
            item_type_id,
            entity_type_id,
            sort: Some(sort),
            direction: Some(direction),
            display: ListDisplay::default(),
        }]);

        Self::upsert(
            chosen,
            (Self::user_id, Self::item_type_id, Self::entity_type_id),
            (Self::sort, Self::direction),
        )
        .await?;

        Ok(())
    }

    /// Remember how the user chose to see the items of one type, or of every type without any.
    pub async fn remember_display(
        user: &User,
        item_type_id: Option<Ulid>,
        display: ListDisplay,
    ) -> laravel::Result<()> {
        let chosen = row!([Self {
            user_id: user.id,
            item_type_id,
            entity_type_id: None,
            sort: None,
            direction: None,
            display,
        }]);

        Self::upsert(
            chosen,
            (Self::user_id, Self::item_type_id, Self::entity_type_id),
            (Self::display,),
        )
        .await?;

        Ok(())
    }
}

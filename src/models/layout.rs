use std::collections::HashSet;

use laravel::db;
use laravel::str::Ulid;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use crate::models::{NamedProperty, TypeProperty};

/// Which properties an item's card shows under its header, and where: two columns side by side, then an area across
/// the card. Properties are named by id, which stays the same when they're renamed; a property in no area isn't on the
/// card. A type stores `None` rather than three empty areas.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, db::Json)]
pub struct ItemTypeLayout {
    pub left: Vec<Ulid>,
    pub right: Vec<Ulid>,
    pub wide: Vec<Ulid>,
}

impl ItemTypeLayout {
    fn areas_mut(&mut self) -> [&mut Vec<Ulid>; 3] {
        [&mut self.left, &mut self.right, &mut self.wide]
    }

    fn is_empty(&self) -> bool {
        self.left.is_empty() && self.right.is_empty() && self.wide.is_empty()
    }

    /// The layout without the properties that aren't in `properties`, or `None` once nothing is placed.
    pub fn keeping(mut self, properties: &[impl TypeProperty]) -> Option<Self> {
        for area in self.areas_mut() {
            keep(area, properties);
        }

        (!self.is_empty()).then_some(self)
    }
}

/// Which properties an entity's card shows under its header, in their order: a single list. Like an item type's, it
/// names them by id, and a type stores `None` rather than an empty list.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, db::Json)]
pub struct EntityTypeLayout(pub Vec<Ulid>);

impl EntityTypeLayout {
    /// The layout with the ids of the type's `properties` in place of their `slugs`, or `None` when nothing is placed.
    /// Every property of any kind may be placed, once.
    pub fn resolve(slugs: &[String], properties: &[NamedProperty<'_>]) -> laravel::Result<Option<Self>> {
        let mut placement = Placement::new(properties);
        let layout = Self(placement.area("layout", slugs));
        placement.check()?;

        Ok(layout.stored())
    }

    /// The layout without the properties that aren't in `properties`, or `None` once nothing is placed.
    pub fn keeping(mut self, properties: &[impl TypeProperty]) -> Option<Self> {
        keep(&mut self.0, properties);

        self.stored()
    }

    fn stored(self) -> Option<Self> {
        (!self.0.is_empty()).then_some(self)
    }
}

fn keep(area: &mut Vec<Ulid>, properties: &[impl TypeProperty]) {
    area.retain(|id| properties.iter().any(|property| property.id() == *id));
}

/// An item type's layout as a form sends it, naming its properties by slug, since the properties of a new type have no
/// id yet.
#[laravel::input]
pub struct LayoutFields {
    #[serde(default)]
    #[validate(max_items(100).message("errors.invalid"))]
    pub left: Vec<String>,
    #[serde(default)]
    #[validate(max_items(100).message("errors.invalid"))]
    pub right: Vec<String>,
    #[serde(default)]
    #[validate(max_items(100).message("errors.invalid"))]
    pub wide: Vec<String>,
}

impl LayoutFields {
    /// The layout with its slugs replaced by the ids of the type's `properties`, or `None` when nothing is placed.
    /// Every property of any kind may be placed, once on the whole card.
    pub fn resolve(self, properties: &[NamedProperty<'_>]) -> laravel::Result<Option<ItemTypeLayout>> {
        let mut placement = Placement::new(properties);
        let layout = ItemTypeLayout {
            left: placement.area("layout.left", &self.left),
            right: placement.area("layout.right", &self.right),
            wide: placement.area("layout.wide", &self.wide),
        };
        placement.check()?;

        Ok((!layout.is_empty()).then_some(layout))
    }
}

/// Turns the slugs of a card's areas into ids, refusing unknown ones and a property placed twice on the card.
struct Placement<'a> {
    properties: &'a [NamedProperty<'a>],
    placed: HashSet<Ulid>,
    errors: InvalidInput,
}

impl<'a> Placement<'a> {
    fn new(properties: &'a [NamedProperty<'a>]) -> Self {
        Self {
            properties,
            placed: HashSet::new(),
            errors: InvalidInput::new(),
        }
    }

    /// The ids of an area's `slugs`. Their errors go to `path`, followed by their position.
    fn area(&mut self, path: &str, slugs: &[String]) -> Vec<Ulid> {
        let mut resolved = Vec::with_capacity(slugs.len());
        for (position, slug) in slugs.iter().enumerate() {
            let path = format!("{path}.{position}");
            match self.properties.iter().find(|property| property.slug == slug) {
                None => {
                    self.errors.add(path, "errors.invalid");
                }
                Some(property) if !self.placed.insert(property.id) => {
                    self.errors.add(path, "errors.layout_property_twice");
                }
                Some(property) => resolved.push(property.id),
            }
        }

        resolved
    }

    fn check(self) -> laravel::Result<()> {
        if self.errors.is_empty() {
            Ok(())
        } else {
            Err(self.errors.into())
        }
    }
}

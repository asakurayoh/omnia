use std::collections::HashSet;

use laravel::db;
use laravel::str::Ulid;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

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

    /// The layout without the properties that aren't in `kept`, or `None` once nothing is placed.
    pub fn keeping(mut self, kept: &HashSet<Ulid>) -> Option<Self> {
        for area in self.areas_mut() {
            area.retain(|property| kept.contains(property));
        }

        (!self.is_empty()).then_some(self)
    }
}

/// A layout as a form sends it, naming its properties by slug, since the properties of a new type have no id yet.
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
    /// The layout with its slugs replaced by the ids of the type's `properties`, given as slug and id, or `None` when
    /// nothing is placed. Every property of any kind may be placed, once on the whole card.
    pub fn resolve<'a>(
        self,
        properties: impl IntoIterator<Item = (&'a str, Ulid)>,
    ) -> laravel::Result<Option<ItemTypeLayout>> {
        let properties: Vec<(&str, Ulid)> = properties.into_iter().collect();
        let mut errors = InvalidInput::new();
        let mut placed = HashSet::new();
        let mut area = |name: &str, slugs: Vec<String>| -> Vec<Ulid> {
            let mut resolved = Vec::with_capacity(slugs.len());
            for (position, slug) in slugs.iter().enumerate() {
                let path = format!("layout.{name}.{position}");
                match properties.iter().find(|(known, _)| known == slug) {
                    None => {
                        errors.add(path, "errors.invalid");
                    }
                    Some((_, id)) if !placed.insert(*id) => {
                        errors.add(path, "errors.layout_property_twice");
                    }
                    Some((_, id)) => resolved.push(*id),
                }
            }
            resolved
        };
        let layout = ItemTypeLayout {
            left: area("left", self.left),
            right: area("right", self.right),
            wide: area("wide", self.wide),
        };

        if !errors.is_empty() {
            return Err(errors.into());
        }
        if layout.is_empty() {
            return Ok(None);
        }

        Ok(Some(layout))
    }
}

use std::collections::{BTreeMap, HashSet};

use laravel::db;
use laravel::str::Ulid;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use crate::models::{EntityField, FieldChoices, NamedProperty, PropertyKind, TypeProperty};

/// Which properties an item's card shows under its header, and where: two columns side by side, then an area across
/// the card. Properties are named by id, which stays the same when they're renamed; a property in no area isn't on the
/// card. A type stores `None` rather than three empty areas.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, db::Json)]
pub struct ItemTypeLayout {
    pub left: Vec<Ulid>,
    pub right: Vec<Ulid>,
    pub wide: Vec<Ulid>,
    /// What the card shows of each entity of a placed property, by the property's id; their titles when it isn't there.
    /// Layouts stored before this choice don't have it.
    #[serde(default)]
    pub fields: BTreeMap<Ulid, Vec<EntityField>>,
}

impl ItemTypeLayout {
    fn areas_mut(&mut self) -> [&mut Vec<Ulid>; 3] {
        [&mut self.left, &mut self.right, &mut self.wide]
    }

    fn is_empty(&self) -> bool {
        self.left.is_empty() && self.right.is_empty() && self.wide.is_empty()
    }

    /// The fields that the card shows of the entities it links to; one may be there several times.
    pub fn entity_fields(&self) -> impl Iterator<Item = &EntityField> {
        self.fields.values().flatten()
    }

    /// The layout without the properties that aren't in `properties`, nor the galleries of its columns, nor the fields
    /// that aren't in `choices` for the entity type of their property, or `None` once nothing is placed.
    pub fn keeping(mut self, properties: &[impl TypeProperty], choices: &FieldChoices) -> Option<Self> {
        for area in self.areas_mut() {
            keep(area, properties);
        }
        for column in [&mut self.left, &mut self.right] {
            column.retain(|id| {
                properties
                    .iter()
                    .any(|property| property.id() == *id && fits_column(property.kind()))
            });
        }
        keep_fields(&mut self.fields, properties, choices);

        (!self.is_empty()).then_some(self)
    }
}

/// Which properties an entity's card shows under its header, in their order: a single list. Like an item type's, it
/// names them by id, with what it shows of their entities, and a type stores `None` rather than an empty list.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, db::Json)]
pub struct EntityTypeLayout {
    pub list: Vec<Ulid>,
    pub fields: BTreeMap<Ulid, Vec<EntityField>>,
}

impl EntityTypeLayout {
    /// The fields that the card shows of the entities it links to; one may be there several times.
    pub fn entity_fields(&self) -> impl Iterator<Item = &EntityField> {
        self.fields.values().flatten()
    }

    /// The layout without the properties and the fields that no longer fit, as for an item type, or `None` once nothing
    /// is placed.
    pub fn keeping(mut self, properties: &[impl TypeProperty], choices: &FieldChoices) -> Option<Self> {
        keep(&mut self.list, properties);
        keep_fields(&mut self.fields, properties, choices);

        (!self.list.is_empty()).then_some(self)
    }
}

/// Whether a property of this kind may be in a column of an item's card: a gallery needs the whole width.
fn fits_column(kind: PropertyKind) -> bool {
    kind != PropertyKind::Gallery
}

fn keep_fields(
    fields: &mut BTreeMap<Ulid, Vec<EntityField>>,
    properties: &[impl TypeProperty],
    choices: &FieldChoices,
) {
    fields.retain(|id, fields| {
        let entity_type = properties
            .iter()
            .find(|property| property.id() == *id)
            .and_then(TypeProperty::entity_type);
        choices.keep(entity_type, fields);
        !fields.is_empty()
    });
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
    /// What the card shows of each entity of a placed property, by the property's slug; the fields are named by id.
    #[serde(default)]
    pub fields: BTreeMap<String, Vec<EntityField>>,
}

impl LayoutFields {
    /// The layout with its slugs replaced by the ids of the type's `properties`, or `None` when nothing is placed.
    /// Every property may be placed, once on the whole card, but a gallery only in the wide area. The fields of a
    /// placed one must be in `choices`, for the entity type it links to.
    pub fn resolve(
        self,
        properties: &[NamedProperty<'_>],
        choices: &FieldChoices,
    ) -> laravel::Result<Option<ItemTypeLayout>> {
        let mut placement = Placement::new(properties);
        let layout = ItemTypeLayout {
            left: placement.column("layout.left", &self.left),
            right: placement.column("layout.right", &self.right),
            wide: placement.area("layout.wide", &self.wide),
            fields: placement.fields("layout.fields", self.fields, choices),
        };
        placement.check()?;

        Ok((!layout.is_empty()).then_some(layout))
    }
}

/// An entity type's layout as a form sends it, naming its properties by slug, like an item type's.
#[laravel::input]
pub struct EntityLayoutFields {
    #[serde(default)]
    #[validate(max_items(100).message("errors.invalid"))]
    pub list: Vec<String>,
    /// What the card shows of each entity of a placed property, by the property's slug; the fields are named by id.
    #[serde(default)]
    pub fields: BTreeMap<String, Vec<EntityField>>,
}

impl EntityLayoutFields {
    /// The layout with its slugs replaced by the ids of the type's `properties`, or `None` when nothing is placed, by
    /// the rules of an item type's.
    pub fn resolve(
        self,
        properties: &[NamedProperty<'_>],
        choices: &FieldChoices,
    ) -> laravel::Result<Option<EntityTypeLayout>> {
        let mut placement = Placement::new(properties);
        let layout = EntityTypeLayout {
            list: placement.area("layout.list", &self.list),
            fields: placement.fields("layout.fields", self.fields, choices),
        };
        placement.check()?;

        Ok((!layout.list.is_empty()).then_some(layout))
    }
}

/// Turns the slugs of a card's areas into ids, refusing unknown ones and a property placed twice on the card, then
/// those of the fields of its entities.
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

    /// [`Self::area`] for a column, where some kinds don't fit.
    fn column(&mut self, path: &str, slugs: &[String]) -> Vec<Ulid> {
        for (position, slug) in slugs.iter().enumerate() {
            let property = self.properties.iter().find(|property| property.slug == slug);
            if property.is_some_and(|property| !fits_column(property.kind)) {
                self.errors
                    .add(format!("{path}.{position}"), "errors.layout_gallery_column");
            }
        }

        self.area(path, slugs)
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

    /// The `fields` of each property by its id, once every area is resolved: only a placed property has some. Their
    /// errors go to `path`, followed by the property's slug.
    fn fields(
        &mut self,
        path: &str,
        fields: BTreeMap<String, Vec<EntityField>>,
        choices: &FieldChoices,
    ) -> BTreeMap<Ulid, Vec<EntityField>> {
        let mut resolved = BTreeMap::new();
        for (slug, fields) in fields.into_iter().filter(|(_, fields)| !fields.is_empty()) {
            let path = format!("{path}.{slug}");
            let placed = self
                .properties
                .iter()
                .find(|property| property.slug == slug && self.placed.contains(&property.id));
            let Some(property) = placed else {
                self.errors.add(path, "errors.invalid");
                continue;
            };
            choices.check(property.entity_type, &fields, &path, &mut self.errors);
            resolved.insert(property.id, fields);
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

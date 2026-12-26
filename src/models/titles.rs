//! The titles and the subtitles of items and entities. They are stored (`title`, `subtitle`), and a type whose header
//! shows the entities of another depends on it: this keeps them in step, and refuses types whose titles would need each
//! other.

use std::collections::{BTreeSet, HashMap, HashSet};

use laravel::str::Ulid;

use crate::models::records::{self, Records};
use crate::models::{
    Entity, EntityType, EntityTypeProperty, Formats, HeadedType, Heading, ItemType, Link, LinkedEntities, LinkedEntity,
    PropertyKind, PropertyValues, TextFormat, TypeProperty,
};

/// How many items or entities are read at once when the titles of many change.
const BATCH: usize = 500;

/// Every type with its properties. The lock on the entity types comes before those on items and entities: whoever
/// writes a title from the entities it shows shares it, and whoever changes what titles show takes it alone. Two saves
/// then never wait for each other, and no title keeps what an entity was.
pub struct Titles {
    /// Each after those that its title shows.
    entity_types: Vec<EntityType>,
    item_types: Vec<ItemType>,
    /// Read once the types are locked, like them: see `actions::isbn_table`.
    formats: Formats,
}

impl Titles {
    /// To write the title of an item, or of the items of a type: nothing that titles show changes until the end of the
    /// transaction.
    pub async fn hold() -> laravel::Result<Self> {
        EntityType::hold_all().await?;

        Self::read().await
    }

    /// To change an entity, which titles may show: no other title is written until the end of the transaction.
    pub async fn lock() -> laravel::Result<Self> {
        EntityType::lock_all().await?;

        Self::read().await
    }

    /// The types as they are, once the transaction has locked the entity types.
    pub async fn read() -> laravel::Result<Self> {
        let mut left: Vec<EntityType> = EntityType::query()
            .with(EntityType::properties_in_order())
            .order_by(EntityType::id)
            .get()
            .await?;

        let mut sorted: Vec<EntityType> = Vec::with_capacity(left.len());
        while !left.is_empty() {
            let is_ready = |entity_type: &EntityType| {
                title_links(entity_type)
                    .filter_map(TypeProperty::entity_type)
                    .all(|shown| sorted.iter().any(|sorted| sorted.id == shown))
            };
            // Only a loop, which `loop_through` finds before it's saved, leaves none ready.
            let next = left.iter().position(is_ready).unwrap_or(0);
            sorted.push(left.remove(next));
        }

        Ok(Self {
            entity_types: sorted,
            item_types: ItemType::ordered().await?,
            formats: Formats::current().await?,
        })
    }

    pub fn get(&self, entity_type: Ulid) -> Option<&EntityType> {
        self.entity_types.iter().find(|known| known.id == entity_type)
    }

    /// The property that makes the title of `entity_type` need itself, through those of other types, if any does.
    pub fn loop_through(&self, entity_type: Ulid) -> Option<&EntityTypeProperty> {
        title_links(self.get(entity_type)?).find(|property| {
            let mut reached = HashSet::new();
            let mut next: Vec<Ulid> = property.entity_type().into_iter().collect();
            while let Some(id) = next.pop() {
                if reached.insert(id) {
                    let shown = self.get(id).into_iter().flat_map(title_links);
                    next.extend(shown.filter_map(TypeProperty::entity_type));
                }
            }

            reached.contains(&entity_type)
        })
    }

    /// The types, of items and of entities, whose header shows the entities of `entity_type`, without another between
    /// them.
    pub fn showing(&self, entity_type: Ulid) -> HashSet<Ulid> {
        types_that(&self.entity_types, |known| shows_entities_of(known, entity_type))
            .chain(types_that(&self.item_types, |known| {
                shows_entities_of(known, entity_type)
            }))
            .collect()
    }

    /// The types, of items and of entities, whose header shows an ISBN: one of its own, or one of the entities it links
    /// to, as a field.
    pub fn showing_isbns(&self) -> HashSet<Ulid> {
        fn is_isbn(property: &impl TypeProperty) -> bool {
            property.rules().and_then(|rules| rules.format) == Some(TextFormat::Isbn)
        }

        self.showing_any(
            matching(&self.entity_types, is_isbn)
                .chain(matching(&self.item_types, is_isbn))
                .collect(),
        )
    }

    /// The same for a date.
    pub fn showing_dates(&self) -> HashSet<Ulid> {
        fn is_date(property: &impl TypeProperty) -> bool {
            property.kind() == PropertyKind::Date
        }

        self.showing_any(
            matching(&self.entity_types, is_date)
                .chain(matching(&self.item_types, is_date))
                .collect(),
        )
    }

    fn showing_any(&self, properties: HashSet<Ulid>) -> HashSet<Ulid> {
        types_that(&self.entity_types, |known| known.header.shows_any(&properties))
            .chain(types_that(&self.item_types, |known| {
                known.header.shows_any(&properties)
            }))
            .collect()
    }

    /// What the header of a type gives to an item or an entity with these `values`.
    pub async fn heading(&self, of_type: &impl HeadedType, values: &PropertyValues) -> laravel::Result<Heading> {
        let linked = self.linked(shown_by(of_type, values)).await?;

        Ok(of_type.heading_of(values, &linked, &self.formats))
    }

    /// Give their new title and subtitle to the items and the entities that show `entity`, whose values have changed,
    /// then to those that show these, until none changes. The activity log has the change of `entity`, not an entry for
    /// each.
    pub async fn refresh_showing(&self, entity: &Entity) -> laravel::Result<()> {
        self.refresh(
            &HashSet::new(),
            HashMap::from([(entity.entity_type_id, vec![entity.id])]),
        )
        .await
    }

    /// Give `entity` its own title and subtitle again, when its links have changed without an edit of it.
    pub async fn refresh_own(&self, entity: &Entity) -> laravel::Result<()> {
        let Some(entity_type) = self.get(entity.entity_type_id) else {
            return Ok(());
        };
        let heading = self.heading(entity_type, &entity.values).await?;

        records::ENTITIES.save_headings(&[(entity.id, heading)]).await
    }

    /// Give the items and the entities of `types` the titles and the subtitles of their headers, then their new ones to
    /// those that show one whose title changed. The activity log has what changed in the types, not an entry for each.
    pub async fn refresh_types(&self, types: &HashSet<Ulid>) -> laravel::Result<()> {
        self.refresh(types, HashMap::new()).await
    }

    /// The same for the items and the entities of every type.
    pub async fn refresh_all(&self) -> laravel::Result<()> {
        let types = types_that(&self.entity_types, |_| true).chain(types_that(&self.item_types, |_| true));

        self.refresh_types(&types.collect()).await
    }

    /// `changed` has, by type, the entities that others may show differently.
    async fn refresh(&self, whole: &HashSet<Ulid>, mut changed: HashMap<Ulid, Vec<Ulid>>) -> laravel::Result<()> {
        for entity_type in &self.entity_types {
            let renamed = self
                .refresh_type(entity_type, &records::ENTITIES, whole, &changed)
                .await?;
            if !renamed.is_empty() {
                changed.entry(entity_type.id).or_default().extend(renamed);
            }
        }

        // A subtitle can show entities of a type that comes later, whose titles were still the former ones. No title
        // does, so nothing else follows.
        for (position, entity_type) in self.entity_types.iter().enumerate() {
            let mut later = changed.clone();
            later.retain(|id, _| self.entity_types[position..].iter().any(|known| known.id == *id));
            self.refresh_type(entity_type, &records::ENTITIES, &HashSet::new(), &later)
                .await?;
        }

        for item_type in &self.item_types {
            self.refresh_type(item_type, &records::ITEMS, whole, &changed).await?;
        }

        Ok(())
    }

    /// Give their title and their subtitle to those of a type, all of them when it's one of `whole`, or else those that
    /// show one of `changed`. Returns those whose title is another one.
    async fn refresh_type(
        &self,
        of_type: &impl HeadedType,
        records: &Records,
        whole: &HashSet<Ulid>,
        changed: &HashMap<Ulid, Vec<Ulid>>,
    ) -> laravel::Result<Vec<Ulid>> {
        let ids = if whole.contains(&of_type.id()) {
            records.ids_of(of_type.id(), None).await?
        } else {
            let linked: HashSet<Ulid> = links(of_type).filter_map(TypeProperty::entity_type).collect();
            let shown: Vec<Ulid> = linked
                .iter()
                .filter_map(|id| changed.get(id))
                .flatten()
                .copied()
                .collect();
            let mut showing = BTreeSet::new();
            for shown in shown.chunks(BATCH) {
                showing.extend(records.ids_of(of_type.id(), Some(shown)).await?);
            }

            showing.into_iter().collect()
        };

        let mut renamed = Vec::new();
        for ids in ids.chunks(BATCH) {
            let titled = records.titled(ids).await?;
            let shown = titled.iter().flat_map(|one| shown_by(of_type, &one.values));
            let linked = self.linked(shown).await?;
            let mut headings = Vec::new();
            for one in titled {
                let heading = of_type.heading_of(&one.values, &linked, &self.formats);
                if heading.title != one.heading.title {
                    renamed.push(one.id);
                }
                if heading != one.heading {
                    headings.push((one.id, heading));
                }
            }
            records.save_headings(&headings).await?;
        }

        Ok(renamed)
    }

    /// The entities `ids` as a header shows them, with their texts in the formats of their properties.
    async fn linked(&self, ids: impl IntoIterator<Item = Ulid>) -> laravel::Result<LinkedEntities> {
        let ids: Vec<Ulid> = ids.into_iter().collect::<BTreeSet<_>>().into_iter().collect();
        let mut linked = LinkedEntities::new();
        for ids in ids.chunks(BATCH) {
            for entity in Entity::query().filter(Entity::id.is_in(ids)).get().await? {
                let shown = match self.get(entity.entity_type_id) {
                    Some(entity_type) => entity.shown(entity_type, &self.formats),
                    None => LinkedEntity {
                        title: entity.title,
                        values: entity.values.0,
                    },
                };
                linked.insert(entity.id, shown);
            }
        }

        Ok(linked)
    }
}

/// The ids of the `types` that `are_wanted`.
fn types_that<T: HeadedType>(types: &[T], are_wanted: impl Fn(&T) -> bool) -> impl Iterator<Item = Ulid> {
    types.iter().filter(move |known| are_wanted(known)).map(HeadedType::id)
}

/// The properties of the `types` that `are_wanted`, by id.
fn matching<T: HeadedType>(types: &[T], are_wanted: impl Fn(&T::Property) -> bool) -> impl Iterator<Item = Ulid> {
    types
        .iter()
        .flat_map(HeadedType::own_properties)
        .filter(move |property| are_wanted(property))
        .map(TypeProperty::id)
}

/// The properties of the type that link to entities and are in its header.
fn links<T: HeadedType>(of_type: &T) -> impl Iterator<Item = &T::Property> {
    of_type
        .own_properties()
        .iter()
        .filter(|property| property.entity_type().is_some() && of_type.header().shows(property.id()))
}

/// Those that are in the title of a template.
fn title_links(entity_type: &EntityType) -> impl Iterator<Item = &EntityTypeProperty> {
    links(entity_type).filter(|property| entity_type.header.titles_show(property.id))
}

fn shows_entities_of(of_type: &impl HeadedType, entity_type: Ulid) -> bool {
    links(of_type).any(|property| property.entity_type() == Some(entity_type))
}

/// The entities that the header may show of an item or an entity with these `values`.
fn shown_by(of_type: &impl HeadedType, values: &PropertyValues) -> Vec<Ulid> {
    links(of_type)
        .filter_map(|property| values.get(&property.id()))
        .flat_map(Link::in_value)
        .map(|link| link.entity)
        .collect()
}

//! The titles of items and entities, and what the lists compare in the order of titles. They are stored (`title`,
//! `sort_title`), and a type whose header or sort title has the entities of another depends on it: this keeps them in
//! step, and refuses types whose titles, or whose sort titles, would need each other.

use std::collections::{BTreeSet, HashMap, HashSet};

use laravel::str::Ulid;

use crate::models::records::{self, Records};
use crate::models::sort_title;
use crate::models::{
    Entity, EntityType, EntityTypeProperty, Formats, HeadedType, ItemType, Link, LinkedEntities, LinkedEntity,
    PropertyKind, PropertyValues, SortTitles, TextFormat, TypeProperty,
};

/// How many items or entities are read at once when the titles of many change.
const BATCH: usize = 500;

/// What an item or an entity stores of its titles; the page renders its own from the values.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoredTitles {
    /// `None` when it's untitled.
    pub title: Option<String>,
    /// What the lists compare; `None` comes last.
    pub sort_title: Option<String>,
}

/// The entities that others may show or sort differently, by type.
#[derive(Clone, Default)]
struct Changed {
    /// Those with another title or other values.
    shown: HashMap<Ulid, Vec<Ulid>>,
    /// Those with another sort title.
    sorted: HashMap<Ulid, Vec<Ulid>>,
}

impl Changed {
    fn add(&mut self, entity_type: Ulid, Written { retitled, resorted }: Written) {
        self.shown.entry(entity_type).or_default().extend(retitled);
        self.sorted.entry(entity_type).or_default().extend(resorted);
    }
}

/// The items or the entities of a type that got another title, or another sort title.
struct Written {
    retitled: Vec<Ulid>,
    resorted: Vec<Ulid>,
}

/// Every type with its properties. The lock on the entity types comes before those on items and entities: whoever
/// writes a title from the entities it shows shares it, and whoever changes what titles show takes it alone. Two saves
/// then never wait for each other, and no title keeps what an entity was.
pub struct Titles {
    /// Each after those that its title shows.
    entity_types: Vec<EntityType>,
    /// The places of the same types in `entity_types`, each after those that its sort title has.
    sort_order: Vec<usize>,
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
        let types: Vec<EntityType> = EntityType::query()
            .with(EntityType::properties_in_order())
            .order_by(EntityType::id)
            .get()
            .await?;
        let entity_types: Vec<EntityType> = after_linked(&types, title_links)
            .into_iter()
            .map(|place| types[place].clone())
            .collect();

        Ok(Self {
            sort_order: after_linked(&entity_types, sort_links),
            entity_types,
            item_types: ItemType::ordered().await?,
            formats: Formats::current().await?,
        })
    }

    pub fn get(&self, entity_type: Ulid) -> Option<&EntityType> {
        self.entity_types.iter().find(|known| known.id == entity_type)
    }

    /// The property that makes the title of `entity_type` need itself, through those of other types, if any does.
    pub fn loop_through(&self, entity_type: Ulid) -> Option<&EntityTypeProperty> {
        self.loop_of(entity_type, title_links)
    }

    /// The same for its sort title.
    pub fn sort_loop_through(&self, entity_type: Ulid) -> Option<&EntityTypeProperty> {
        self.loop_of(entity_type, sort_links)
    }

    fn loop_of<'a, L: Iterator<Item = &'a EntityTypeProperty>>(
        &'a self,
        entity_type: Ulid,
        links: impl Fn(&'a EntityType) -> L,
    ) -> Option<&'a EntityTypeProperty> {
        links(self.get(entity_type)?).find(|property| {
            let mut reached = HashSet::new();
            let mut next: Vec<Ulid> = property.entity_type().into_iter().collect();
            while let Some(id) = next.pop() {
                if reached.insert(id) {
                    let linked = self.get(id).into_iter().flat_map(&links);
                    next.extend(linked.filter_map(TypeProperty::entity_type));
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

    /// What an item or an entity of a type stores with these `values`.
    pub async fn of(&self, of_type: &impl HeadedType, values: &PropertyValues) -> laravel::Result<StoredTitles> {
        let (shown, sorted) = self.linked(linked_by(of_type, values)).await?;

        Ok(self.made(of_type, values, &shown, &sorted))
    }

    /// The same, once the entities that the values link to are read.
    fn made(
        &self,
        of_type: &impl HeadedType,
        values: &PropertyValues,
        shown: &LinkedEntities,
        sorted: &SortTitles,
    ) -> StoredTitles {
        let heading = of_type.heading_of(values, shown, &self.formats);

        StoredTitles {
            sort_title: sort_title::stored(of_type.sort_title(), of_type.own_properties(), values, sorted, &heading),
            title: heading.title,
        }
    }

    /// Give their new titles to the items and the entities that depend on `entity`, whose values have changed, then to
    /// those that depend on these, until none changes. The activity log has the change of `entity`, not an entry for
    /// each.
    pub async fn refresh_showing(&self, entity: &Entity) -> laravel::Result<()> {
        let mut changed = Changed::default();
        changed.add(
            entity.entity_type_id,
            Written {
                retitled: vec![entity.id],
                resorted: vec![entity.id],
            },
        );

        self.refresh(&HashSet::new(), changed).await
    }

    /// Give `entity` its own titles again, when its links have changed without an edit of it.
    pub async fn refresh_own(&self, entity: &Entity) -> laravel::Result<()> {
        let Some(entity_type) = self.get(entity.entity_type_id) else {
            return Ok(());
        };
        let titles = self.of(entity_type, &entity.values).await?;

        records::ENTITIES.save_titles(&[(entity.id, titles)]).await
    }

    /// Give the items and the entities of `types` the titles that their types make, then their new ones to those that
    /// depend on one that changed. The activity log has what changed in the types, not an entry for each.
    pub async fn refresh_types(&self, types: &HashSet<Ulid>) -> laravel::Result<()> {
        self.refresh(types, Changed::default()).await
    }

    /// The same for the items and the entities of every type.
    pub async fn refresh_all(&self) -> laravel::Result<()> {
        let types = types_that(&self.entity_types, |_| true).chain(types_that(&self.item_types, |_| true));

        self.refresh_types(&types.collect()).await
    }

    async fn refresh(&self, whole: &HashSet<Ulid>, mut changed: Changed) -> laravel::Result<()> {
        for entity_type in &self.entity_types {
            let written = self
                .refresh_type(entity_type, &records::ENTITIES, whole, &changed)
                .await?;
            changed.add(entity_type.id, written);
        }

        // Every title is now right. A subtitle, which a sort title can have, can show entities of a type that came
        // later, and a sort title can have theirs: these were still the former ones.
        for place in &self.sort_order {
            let entity_type = &self.entity_types[*place];
            let mut later = changed.clone();
            later
                .shown
                .retain(|id, _| self.entity_types[*place..].iter().any(|known| known.id == *id));
            let written = self
                .refresh_type(entity_type, &records::ENTITIES, &HashSet::new(), &later)
                .await?;
            changed.add(entity_type.id, written);
        }

        for item_type in &self.item_types {
            self.refresh_type(item_type, &records::ITEMS, whole, &changed).await?;
        }

        Ok(())
    }

    /// Give their titles to those of a type, all of them when it's one of `whole`, or else those that depend on one
    /// of `changed`. Returns those that got others.
    async fn refresh_type(
        &self,
        of_type: &impl HeadedType,
        records: &Records,
        whole: &HashSet<Ulid>,
        changed: &Changed,
    ) -> laravel::Result<Written> {
        let ids = if whole.contains(&of_type.id()) {
            records.ids_of(of_type.id(), None).await?
        } else {
            let shown = of_types(header_links(of_type), &changed.shown);
            let linked: BTreeSet<Ulid> = shown.chain(of_types(sort_links(of_type), &changed.sorted)).collect();
            let linked: Vec<Ulid> = linked.into_iter().collect();
            let mut depending = BTreeSet::new();
            for linked in linked.chunks(BATCH) {
                depending.extend(records.ids_of(of_type.id(), Some(linked)).await?);
            }

            depending.into_iter().collect()
        };

        let mut written = Written {
            retitled: Vec::new(),
            resorted: Vec::new(),
        };
        for ids in ids.chunks(BATCH) {
            let titled = records.titled(ids).await?;
            let linked = titled.iter().flat_map(|one| linked_by(of_type, &one.values));
            let (shown, sorted) = self.linked(linked).await?;
            let mut changes = Vec::new();
            for one in titled {
                let titles = self.made(of_type, &one.values, &shown, &sorted);
                if titles.title != one.titles.title {
                    written.retitled.push(one.id);
                }
                if titles.sort_title != one.titles.sort_title {
                    written.resorted.push(one.id);
                }
                if titles != one.titles {
                    changes.push((one.id, titles));
                }
            }
            records.save_titles(&changes).await?;
        }

        Ok(written)
    }

    /// The entities `ids` as a header shows them, with their texts in the formats of their properties, and their sort
    /// titles.
    async fn linked(&self, ids: impl IntoIterator<Item = Ulid>) -> laravel::Result<(LinkedEntities, SortTitles)> {
        let ids: Vec<Ulid> = ids.into_iter().collect::<BTreeSet<_>>().into_iter().collect();
        let (mut linked, mut sorted) = (LinkedEntities::new(), SortTitles::new());
        for ids in ids.chunks(BATCH) {
            for mut entity in Entity::query().filter(Entity::id.is_in(ids)).get().await? {
                if let Some(sort_title) = entity.sort_title.take() {
                    sorted.insert(entity.id, sort_title);
                }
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

        Ok((linked, sorted))
    }
}

/// The places of the `types`, each after those that its `links` lead to.
fn after_linked<'a, L: Iterator<Item = &'a EntityTypeProperty>>(
    types: &'a [EntityType],
    links: impl Fn(&'a EntityType) -> L,
) -> Vec<usize> {
    let mut left: Vec<usize> = (0..types.len()).collect();
    let mut sorted: Vec<usize> = Vec::with_capacity(types.len());
    while !left.is_empty() {
        let is_ready = |place: &usize| {
            links(&types[*place])
                .filter_map(TypeProperty::entity_type)
                .all(|linked| sorted.iter().any(|sorted| types[*sorted].id == linked))
        };
        // Only a loop, which `loop_of` finds before it's saved, leaves none ready.
        let next = left.iter().position(is_ready).unwrap_or(0);
        sorted.push(left.remove(next));
    }

    sorted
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

/// The properties of the type that link to entities.
fn links<T: HeadedType>(of_type: &T) -> impl Iterator<Item = &T::Property> {
    of_type
        .own_properties()
        .iter()
        .filter(|property| property.entity_type().is_some())
}

/// Those that are in its header.
fn header_links<T: HeadedType>(of_type: &T) -> impl Iterator<Item = &T::Property> {
    links(of_type).filter(|property| of_type.header().shows(property.id()))
}

/// Those that are in the title of a template.
fn title_links(entity_type: &EntityType) -> impl Iterator<Item = &EntityTypeProperty> {
    links(entity_type).filter(|property| entity_type.header.titles_show(property.id))
}

/// Those that are in its sort title.
fn sort_links<T: HeadedType>(of_type: &T) -> impl Iterator<Item = &T::Property> {
    links(of_type).filter(|property| {
        of_type
            .sort_title()
            .is_some_and(|sort_title| sort_title.has(property.id()))
    })
}

fn shows_entities_of(of_type: &impl HeadedType, entity_type: Ulid) -> bool {
    header_links(of_type).any(|property| property.entity_type() == Some(entity_type))
}

/// Those of `entities`, by type, that the `links` can lead to.
fn of_types<'a, P: TypeProperty + 'a>(
    links: impl Iterator<Item = &'a P>,
    entities: &HashMap<Ulid, Vec<Ulid>>,
) -> impl Iterator<Item = Ulid> {
    links
        .filter_map(|property| entities.get(&property.entity_type()?))
        .flatten()
        .copied()
}

/// The entities that the header or the sort title may have of an item or an entity with these `values`.
fn linked_by(of_type: &impl HeadedType, values: &PropertyValues) -> Vec<Ulid> {
    header_links(of_type)
        .chain(sort_links(of_type))
        .filter_map(|property| values.get(&property.id()))
        .flat_map(Link::in_value)
        .map(|link| link.entity)
        .collect()
}

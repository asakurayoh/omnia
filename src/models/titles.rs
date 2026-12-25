//! The titles of entities. They are stored (`entities.title`), and a type whose title shows the entities of another
//! depends on it: this keeps them in step, and refuses types whose titles would need each other.

use std::collections::{BTreeSet, HashMap, HashSet};

use laravel::db;
use laravel::model::update;
use laravel::str::Ulid;
use serde_json::{Value, json};

use crate::models::{
    Entity, EntityType, EntityTypeProperty, Formats, Link, LinkedEntities, LinkedEntity, PropertyKind, PropertyValues,
    TextFormat, TypeProperty,
};

/// How many entities are read at once when the titles of many change.
const BATCH: usize = 500;

/// Every entity type with its properties, each after those that its title shows. The rows of entities are locked in this
/// order, then by id, so that two saves never wait for each other.
pub struct Titles {
    types: Vec<EntityType>,
    /// Read once the types are locked, like them: see `actions::isbn_table`.
    formats: Formats,
}

impl Titles {
    /// The types as they are, which can't change until the end of the transaction.
    pub async fn hold() -> laravel::Result<Self> {
        EntityType::hold_all().await?;

        Self::read().await
    }

    /// The types as they are, once the transaction has locked them.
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
            types: sorted,
            formats: Formats::current().await?,
        })
    }

    pub fn get(&self, entity_type: Ulid) -> Option<&EntityType> {
        self.types.iter().find(|known| known.id == entity_type)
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

    /// The types whose title shows the entities of `entity_type`, without another between them.
    pub fn showing(&self, entity_type: Ulid) -> impl Iterator<Item = Ulid> {
        self.types
            .iter()
            .filter(move |known| title_links(known).any(|property| property.entity_type() == Some(entity_type)))
            .map(|known| known.id)
    }

    /// The types whose title shows an ISBN: one of its entity, or one of the entities it links to, as a field.
    pub fn showing_isbns(&self) -> HashSet<Ulid> {
        self.showing_any(|property| property.rules().and_then(|rules| rules.format) == Some(TextFormat::Isbn))
    }

    /// The same for a date.
    pub fn showing_dates(&self) -> HashSet<Ulid> {
        self.showing_any(|property| property.kind == PropertyKind::Date)
    }

    fn showing_any(&self, is_shown: impl Fn(&EntityTypeProperty) -> bool) -> HashSet<Ulid> {
        let shown: HashSet<Ulid> = self
            .types
            .iter()
            .flat_map(|known| &known.properties)
            .filter(|property| is_shown(property))
            .map(|property| property.id)
            .collect();

        self.types
            .iter()
            .filter(|known| known.header.titles_show_any(&shown))
            .map(|known| known.id)
            .collect()
    }

    /// Keep the entities that the title of an entity of `entity_type` shows, by the `values` a form sends, as they are
    /// until the end of the transaction. Before the entity itself: whoever edits one of them then changes the titles
    /// that show it.
    pub async fn hold_shown(&self, entity_type: &EntityType, values: &HashMap<String, Value>) -> laravel::Result<()> {
        let shown: Vec<(Ulid, &Value)> = title_links(entity_type)
            .filter_map(|property| Some((property.entity_type()?, values.get(&property.id.to_string())?)))
            .collect();

        for known in &self.types {
            let ids: BTreeSet<String> = shown
                .iter()
                .filter(|(linked, _)| *linked == known.id)
                .flat_map(|(_, value)| Link::in_value(value))
                .map(|link| link.entity.to_string())
                .collect();
            if !ids.is_empty() {
                let ids: Vec<String> = ids.into_iter().collect();
                db::query!("SELECT id FROM entities WHERE id IN ({...ids}) ORDER BY id FOR SHARE")
                    .select()
                    .await?;
            }
        }

        Ok(())
    }

    /// The title that its type's header gives to an entity with these `values`.
    pub async fn title(&self, entity_type: &EntityType, values: &PropertyValues) -> laravel::Result<Option<String>> {
        let linked = self.linked(shown_by(entity_type, values)).await?;

        Ok(entity_type.title_of(values, &linked, &self.formats))
    }

    /// Give their new title to the entities whose title shows `entity`, whose values have changed, then to those whose
    /// title shows them, until none changes. The activity log has the change of `entity`, not an entry for each.
    pub async fn refresh_showing(&self, entity: &Entity) -> laravel::Result<()> {
        self.refresh(
            &HashSet::new(),
            HashMap::from([(entity.entity_type_id, vec![entity.id])]),
        )
        .await
    }

    /// Give the entities of `entity_types` the titles of their headers, then their new ones to those whose title shows
    /// one that changed. The activity log has what changed in the types, not an entry for each.
    pub async fn refresh_types(&self, entity_types: &HashSet<Ulid>) -> laravel::Result<()> {
        self.refresh(entity_types, HashMap::new()).await
    }

    /// `changed` has, by type, the entities that others may show differently.
    async fn refresh(&self, whole: &HashSet<Ulid>, mut changed: HashMap<Ulid, Vec<Ulid>>) -> laravel::Result<()> {
        for entity_type in &self.types {
            let ids = if whole.contains(&entity_type.id) {
                lock_all_of(entity_type.id).await?
            } else {
                lock_showing(entity_type, &changed).await?
            };

            let mut renamed = Vec::new();
            for ids in ids.chunks(BATCH) {
                let entities = Entity::query().filter(Entity::id.is_in(ids)).get().await?;
                let shown = entities.iter().flat_map(|entity| shown_by(entity_type, &entity.values));
                let linked = self.linked(shown).await?;
                for entity in &entities {
                    let title = entity_type.title_of(&entity.values, &linked, &self.formats);
                    if title != entity.title {
                        // It follows from another entity or from the type: it isn't an edit of this one.
                        let updated_at = entity.updated_at;
                        update!(Entity::query().filter(Entity::id.eq(entity.id)) { title, updated_at }).await?;
                        renamed.push(entity.id);
                    }
                }
            }
            if !renamed.is_empty() {
                changed.entry(entity_type.id).or_default().extend(renamed);
            }
        }

        Ok(())
    }

    /// The entities `ids` as a title shows them, with their texts in the formats of their properties.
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

/// The properties of the type that link to entities and are in the title of a template.
fn title_links(entity_type: &EntityType) -> impl Iterator<Item = &EntityTypeProperty> {
    entity_type
        .properties
        .iter()
        .filter(|property| property.entity_type().is_some() && entity_type.header.titles_show(property.id))
}

/// The entities that the title of one with these `values` may show.
fn shown_by(entity_type: &EntityType, values: &PropertyValues) -> Vec<Ulid> {
    title_links(entity_type)
        .filter_map(|property| values.get(&property.id))
        .flat_map(Link::in_value)
        .map(|link| link.entity)
        .collect()
}

/// The ids of the type's entities, which can't change until the end of the transaction. An item can still link to them:
/// see `Entity::lock`.
async fn lock_all_of(entity_type: Ulid) -> laravel::Result<Vec<Ulid>> {
    let entity_type = entity_type.to_string();
    let rows = db::query!("SELECT id FROM entities WHERE entity_type_id = {entity_type} ORDER BY id FOR NO KEY UPDATE")
        .select()
        .await?;

    rows.iter().map(|row| row.try_get("id")).collect()
}

/// The same for those of the type's entities whose title may show one of `changed`.
async fn lock_showing(entity_type: &EntityType, changed: &HashMap<Ulid, Vec<Ulid>>) -> laravel::Result<Vec<Ulid>> {
    let mut properties = Vec::new();
    let mut shown: Vec<Ulid> = Vec::new();
    for property in title_links(entity_type) {
        if let Some(entities) = property.entity_type().and_then(|linked| changed.get(&linked)) {
            properties.push(property.id.to_string());
            shown.extend(entities);
        }
    }
    if shown.is_empty() {
        return Ok(Vec::new());
    }

    // As a single binding: many entities may have changed.
    let (entity_type, shown) = (entity_type.id.to_string(), json!(shown).to_string());
    let rows = db::query!(
        r#"SELECT id
           FROM entities
           WHERE entity_type_id = {entity_type}
               AND EXISTS (
                   SELECT 1
                   FROM jsonb_each(entities."values") AS entry (property, links)
                   CROSS JOIN LATERAL jsonb_array_elements(
                       CASE jsonb_typeof(links) WHEN 'array' THEN links ELSE '[]' END
                   ) AS link
                   WHERE property IN ({...properties})
                       AND COALESCE(link ->> 'entity', link #>> '{{}}')
                           IN (SELECT jsonb_array_elements_text({shown}::text::jsonb))
               )
           ORDER BY id
           FOR NO KEY UPDATE"#
    )
    .select()
    .await?;

    rows.iter().map(|row| row.try_get("id")).collect()
}

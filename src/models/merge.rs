//! The merge of two entities: what becomes of the links to the one that goes, in the values of items and of other
//! entities.

use laravel::str::Ulid;
use serde_json::json;

use crate::models::{Link, PropertyKind, PropertyValues, TypeProperty};

/// Two entities of a type, of which one is deleted.
#[derive(Clone, Copy, Debug)]
pub struct Merge {
    pub kept: Ulid,
    pub deleted: Ulid,
}

impl Merge {
    /// The `values` of the item or the entity `owner`, whose links to the entity deleted lead to the one kept.
    /// `properties` are those of its type, and may include others.
    pub(super) fn apply(self, owner: Ulid, properties: &[impl TypeProperty], values: &mut PropertyValues) {
        for property in properties
            .iter()
            .filter(|property| property.kind() == PropertyKind::Entity)
        {
            let Some(value) = values.get_mut(&property.id()) else {
                continue;
            };
            let has_entities = property
                .link_value()
                .is_some_and(|value| value.kind == PropertyKind::Entity);
            let links: Vec<Link> = Link::in_value(value).collect();
            let links = if owner == self.kept {
                self.without_deleted(links, has_entities)
            } else {
                self.redirected(&links, has_entities)
            };

            if links.is_empty() {
                values.remove(&property.id());
            } else {
                let with_value = property.link_value().is_some();
                *value = links.into_iter().map(|link| link.stored(with_value)).collect();
            }
        }
    }

    /// The links of the entity kept, without those to the other one, which would lead to itself. An entity associated
    /// with the other one stays, without its value, unless it has another row.
    fn without_deleted(self, mut links: Vec<Link>, has_entities: bool) -> Vec<Link> {
        links.retain(|link| link.entity != self.deleted);

        let mut left: Vec<Link> = Vec::with_capacity(links.len());
        for (index, link) in links.iter().enumerate() {
            if !has_entities || link.value != Some(json!(self.deleted)) {
                left.push(link.clone());
                continue;
            }
            let has_another = left
                .iter()
                .chain(&links[index + 1..])
                .any(|other| other.entity == link.entity && other.value != link.value);
            if !has_another {
                left.push(Link {
                    value: None,
                    ..link.clone()
                });
            }
        }

        left
    }

    /// The links once they lead to the entity kept. Of the rows that only the merge makes the same, the first stays.
    /// When the entity kept was there too, it has one row for each of its values, or a single one without any.
    fn redirected(self, links: &[Link], has_entities: bool) -> Vec<Link> {
        let had = |entity: Ulid| links.iter().any(|link| link.entity == entity);
        let had_both = had(self.kept) && had(self.deleted);

        let mut merged: Vec<Link> = Vec::with_capacity(links.len());
        for link in links {
            let new = self.redirect(link, has_entities);
            let is_merged = had_both && new.entity == self.kept;
            let was_another = || {
                links
                    .iter()
                    .any(|other| other != link && self.redirect(other, has_entities) == new)
            };
            if merged.contains(&new) && (is_merged || was_another()) {
                continue;
            }
            if is_merged {
                if new.value.is_none() && merged.iter().any(|other| other.entity == self.kept) {
                    continue;
                }
                let is_empty = |other: &&mut Link| other.entity == self.kept && other.value.is_none();
                if let Some(empty) = merged.iter_mut().find(is_empty) {
                    empty.value = new.value;
                    continue;
                }
            }
            merged.push(new);
        }

        merged
    }

    fn redirect(self, link: &Link, has_entities: bool) -> Link {
        let mut link = link.clone();
        if link.entity == self.deleted {
            link.entity = self.kept;
        }
        if has_entities && link.value == Some(json!(self.deleted)) {
            link.value = Some(json!(self.kept));
        }

        link
    }
}

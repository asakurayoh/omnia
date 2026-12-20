use std::collections::HashSet;

use laravel::auth::policy;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model, update};
use laravel::prelude::*;
use laravel::str::{self, Ulid};
use laravel::time::Timestamp;
use laravel::validation::{Field, RuleError, ValidationRule, invalid};
use serde::{Deserialize, Serialize};
use spatie_activitylog::{ActivityDraft, ActivityModel, LogOptions};
use spatie_permission::HasRoles;

use crate::models::{ItemTypeHeader, ItemTypeProperty, LogName, PropertyKind, User, permissions};

/// The grammatical gender of a type's name, so French text can say « Nouvelle figurine » or « Nouveau livre ».
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Gender {
    Masculine,
    Feminine,
}

/// A kind of item, like books, DVDs, vinyls or figurines, defined by an administrator with its own properties.
#[model]
pub struct ItemType {
    pub id: Ulid,
    pub singular: String,
    pub plural: String,
    pub gender: Gender,
    pub slug: String,
    pub position: i32,
    pub header: ItemTypeHeader,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub properties: HasMany<ItemTypeProperty>,
}

impl ItemType {
    /// Every item type in the administrator's order, with its properties in theirs.
    pub async fn ordered() -> laravel::Result<Vec<Self>> {
        Self::query()
            .with(Self::properties.query(|properties| properties.order_by(ItemTypeProperty::position)))
            .order_by(Self::position)
            .order_by(Self::id)
            .get()
            .await
    }

    /// The position after the last type, where a new one goes.
    pub async fn next_position() -> laravel::Result<i32> {
        let last: Option<i32> = Self::query().max(Self::position).await?;

        Ok(last.map_or(0, |last| last + 1))
    }

    /// Put the types in the order of `ids`. Types left out keep their position.
    pub async fn reorder(ids: &[Ulid]) -> laravel::Result<()> {
        for (position, id) in (0..).zip(ids) {
            update!(Self::query().filter(Self::id.eq(*id)) { position }).await?;
        }

        Ok(())
    }

    /// Make the type's properties match `fields`, in their order: a field with an `id` updates that property, one
    /// without adds a property, and properties left out are deleted. The header drops the properties deleted or no
    /// longer fit for it, unless that leaves a template without a title. Run it in a transaction, as
    /// `actions::item_types` does: a field that fails returns the validation error after earlier fields were written.
    /// New properties take their ids from `new_ids`, in their order, then fresh ones.
    pub async fn save_properties(
        &mut self,
        fields: Vec<PropertyFields>,
        new_ids: impl IntoIterator<Item = Ulid>,
    ) -> laravel::Result<()> {
        let mut new_ids = new_ids.into_iter();
        let mut slugs = HashSet::new();
        for (index, field) in fields.iter().enumerate() {
            if !slugs.insert(field.slug.as_str()) {
                invalid!(format!("properties.{index}.slug") => "errors.slug_taken");
            }
        }

        let kept: Vec<Ulid> = fields.iter().filter_map(|field| field.id).collect();
        let (mut existing, removed): (Vec<_>, Vec<_>) = self
            .properties()
            .get()
            .await?
            .into_iter()
            .partition(|property| kept.contains(&property.id));

        // One by one rather than in one query, so that the activity log records each deletion...
        for property in removed {
            property.delete().await?;
        }

        for (position, (index, field)) in (0..).zip(fields.into_iter().enumerate()) {
            let Some(id) = field.id else {
                let id = new_ids.next().unwrap_or_else(str::ulid);
                create!(self.properties() {
                    id,
                    label: field.label,
                    slug: field.slug,
                    kind: field.kind,
                    required: field.required,
                    position,
                })
                .await?;
                continue;
            };

            let Some(property) = existing.iter_mut().find(|property| property.id == id) else {
                invalid!(format!("properties.{index}.id") => "errors.invalid");
            };

            update!(property {
                label: field.label,
                slug: field.slug,
                kind: field.kind,
                required: field.required,
                position,
            })
            .await?;
        }

        self.drop_properties_leaving_header().await
    }

    async fn drop_properties_leaving_header(&mut self) -> laravel::Result<()> {
        let fit_for_header: HashSet<Ulid> = self
            .properties()
            .get()
            .await?
            .into_iter()
            .filter(|property| property.kind.fits_header())
            .map(|property| property.id)
            .collect();

        let mut header = self.header.clone();
        if header.keep_only(&fit_for_header)? {
            update!(self { header }).await?;
        }

        Ok(())
    }
}

#[factory(ItemType)]
pub struct ItemTypeFactory;

impl ItemTypeFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ItemType> {
        let singular = fake.word();
        create!(ItemType {
            plural: format!("{singular}s"),
            singular,
            gender: Gender::Masculine,
            slug: fake.unique().slug(),
            position: 0,
            header: ItemTypeHeader::default(),
        })
    }
}

impl ActivityModel for ItemType {
    fn get_activitylog_options(&self) -> LogOptions {
        LogName::ItemTypes
            .options()
            .log_only(["singular", "plural", "gender", "slug", "header"])
    }

    // The log shows the name the type had then, even once it's renamed or deleted.
    fn before_activity_logged(&self, activity: &mut ActivityDraft, _event: &str) -> spatie_activitylog::Result<()> {
        activity.properties.insert("name".into(), self.plural.clone().into());

        Ok(())
    }
}

/// A property as a form sends it, when creating a type or changing its properties.
#[laravel::input]
pub struct PropertyFields {
    /// The property it changes, or none for a new one.
    pub id: Option<Ulid>,
    #[validate(required.message("errors.required"), max_length(255).message("errors.too_long"))]
    pub label: String,
    #[validate(
        required.message("errors.required"),
        max_length(255).message("errors.too_long"),
        Slug
    )]
    pub slug: String,
    #[validate(invalid = "errors.invalid")]
    pub kind: PropertyKind,
    #[serde(default)]
    pub required: bool,
}

/// Lowercase letters and digits, in words joined by single dashes, like `comic-books`: the part of an address that
/// names a type, or the key of a property.
pub struct Slug;

impl ValidationRule for Slug {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(value) if is_slug(value) => Ok(()),
            _ => Err(field.reject("errors.slug_format")),
        }
    }
}

fn is_slug(value: &str) -> bool {
    value.split('-').all(|word| {
        !word.is_empty()
            && word
                .chars()
                .all(|character| character.is_ascii_lowercase() || character.is_ascii_digit())
    })
}

/// Only users allowed to manage item types define them.
pub struct ItemTypePolicy;

#[policy]
impl ItemTypePolicy {
    pub async fn manage(user: &User) -> laravel::Result<bool> {
        user.has_permission_to(permissions::MANAGE_ITEM_TYPES).await
    }
}

#[cfg(test)]
mod tests {
    use super::is_slug;

    #[test]
    fn slugs_are_lowercase_words_joined_by_dashes() {
        assert!(is_slug("comic-books"));
        assert!(is_slug("vinyl45"));
    }

    #[test]
    fn slugs_reject_other_characters_and_stray_dashes() {
        for value in [
            "Comic",
            "comic_books",
            "-comic",
            "comic-",
            "comic--books",
            "bandes-dessinées",
        ] {
            assert!(!is_slug(value), "{value}");
        }
    }
}

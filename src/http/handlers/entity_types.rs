use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::entity_types::{self, Names};
use crate::models::{
    Entity, EntityLayoutFields, EntityType, EntityTypePolicy, Gender, HeaderFields, ItemType, PropertyFields,
    SentProperties, Slug, TypeRuleFields, User,
};
use crate::support::toast;

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(EntityTypePolicy::manage, ()).await?;

    let mut entity_types = EntityType::ordered().await?;
    entity_types.load_count(EntityType::entities).await?;
    let uses = Entity::property_uses().await?;
    let item_types = ItemType::ordered().await?;
    let mut showing_types = ItemType::names_by_entity_field(&item_types);
    for (property, names) in EntityType::names_by_entity_field(&entity_types) {
        showing_types.entry(property).or_default().extend(names);
    }

    Ok(inertia::render(
        "EntityTypes/Index",
        props! {
            linkedEntityTypes => EntityType::names_by_entity_type(&entity_types),
            entityTypes => entity_types,
            propertyEntityCounts => uses.values,
            severalValuesEntityCounts => uses.several,
            linkValueEntityCounts => uses.link_values,
            dateEntityCounts => uses.dates,
            galleryImageCounts => uses.images,
            imageCounts => Entity::image_counts().await?,
            linkedItemTypes => ItemType::names_by_entity_type(&item_types),
            showingTypes => showing_types,
        },
    ))
}

/// A new type with its properties, its header and its layout. The wizard also sends it after its first step, as a live
/// validation of the name fields only.
#[laravel::input]
#[validate(authorize(EntityTypePolicy::manage))]
pub struct StoreEntityType {
    #[validate(required.message("errors.required"), max_length(255).message("errors.too_long"))]
    singular: String,
    #[validate(required.message("errors.required"), max_length(255).message("errors.too_long"))]
    plural: String,
    #[validate(invalid = "errors.invalid")]
    gender: Gender,
    #[validate(
        required.message("errors.required"),
        max_length(255).message("errors.too_long"),
        Slug,
        unique(EntityType::slug).message("errors.slug_taken")
    )]
    slug: String,
    #[serde(default)]
    allows_image: bool,
    #[serde(default)]
    has_page: bool,
    #[validate(
        required.message("errors.properties_required"),
        max_items(100).message("errors.invalid")
    )]
    properties: Vec<PropertyFields>,
    /// What the properties require of each other, by slug.
    #[validate(max_items(100).message("errors.invalid"), invalid = "errors.invalid")]
    validation: Option<Vec<TypeRuleFields>>,
    #[validate(required.message("errors.required"))]
    header: HeaderFields,
    /// Left out, the type's cards show nothing under their header.
    layout: Option<EntityLayoutFields>,
}

pub async fn store(Valid(form): Valid<StoreEntityType>) -> laravel::Result<Redirect> {
    let entity_type = entity_types::create(
        Names {
            singular: form.singular,
            plural: form.plural,
            gender: form.gender,
            slug: form.slug,
        },
        form.allows_image,
        form.has_page,
        SentProperties {
            fields: form.properties,
            validation: form.validation,
        },
        form.header,
        form.layout,
    )
    .await?;

    toast::success_naming("entity_types.created", &entity_type.plural)?;

    Ok(Redirect::to("/entity-types"))
}

#[laravel::input]
#[validate(authorize(EntityTypePolicy::manage))]
pub struct UpdateEntityType {
    #[validate(required.message("errors.required"), max_length(255).message("errors.too_long"))]
    singular: String,
    #[validate(required.message("errors.required"), max_length(255).message("errors.too_long"))]
    plural: String,
    #[validate(invalid = "errors.invalid")]
    gender: Gender,
    #[validate(
        required.message("errors.required"),
        max_length(255).message("errors.too_long"),
        Slug,
        unique(EntityType::slug, ignore = route).message("errors.slug_taken")
    )]
    slug: String,
    /// Left out, it stays as it is.
    allows_image: Option<bool>,
    /// The same.
    has_page: Option<bool>,
    /// How many images turning the option off may delete.
    #[serde(default)]
    delete_images: u64,
}

pub async fn update(mut entity_type: EntityType, Valid(form): Valid<UpdateEntityType>) -> laravel::Result<Redirect> {
    let names = Names {
        singular: form.singular,
        plural: form.plural,
        gender: form.gender,
        slug: form.slug,
    };
    entity_types::update(
        &mut entity_type,
        names,
        form.allows_image,
        form.has_page,
        form.delete_images,
    )
    .await?;

    toast::success_naming("entity_types.saved", &entity_type.plural)?;

    Ok(Redirect::to("/entity-types"))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, entity_type: EntityType) -> laravel::Result<Redirect> {
    user.authorize(EntityTypePolicy::manage, ()).await?;

    let name = entity_type.plural.clone();
    entity_types::delete(entity_type).await?;

    toast::success_naming("entity_types.deleted", &name)?;

    Ok(Redirect::to("/entity-types"))
}

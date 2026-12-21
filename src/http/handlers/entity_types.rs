use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::actions::entity_types;
use crate::models::{Entity, EntityType, EntityTypePolicy, Gender, HeaderFields, ItemType, PropertyFields, Slug, User};
use crate::support::toast;

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(EntityTypePolicy::manage, ()).await?;

    let mut entity_types = EntityType::ordered().await?;
    entity_types.load_count(EntityType::entities).await?;

    Ok(inertia::render(
        "EntityTypes/Index",
        props! {
            entityTypes => entity_types,
            propertyEntityCounts => Entity::counts_by_property(None).await?,
            linkedItemTypes => ItemType::names_by_entity_type().await?,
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
    #[validate(
        required.message("errors.properties_required"),
        max_items(100).message("errors.invalid")
    )]
    properties: Vec<PropertyFields>,
    #[validate(required.message("errors.required"))]
    header: HeaderFields,
    /// Left out, the type's cards show nothing under their header.
    #[validate(max_items(100).message("errors.invalid"))]
    layout: Option<Vec<String>>,
}

pub async fn store(Valid(form): Valid<StoreEntityType>) -> laravel::Result<Redirect> {
    let entity_type = entity_types::create(
        form.singular,
        form.plural,
        form.gender,
        form.slug,
        form.properties,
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
}

pub async fn update(mut entity_type: EntityType, Valid(form): Valid<UpdateEntityType>) -> laravel::Result<Redirect> {
    update!(entity_type {
        singular: form.singular,
        plural: form.plural,
        gender: form.gender,
        slug: form.slug,
    })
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

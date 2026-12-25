use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::actions::item_types;
use crate::models::{
    EntityType, Gender, HeaderFields, Item, ItemLink, ItemType, ItemTypePolicy, LayoutFields, PropertyFields,
    SentProperties, SharedProperty, Slug, TypeRuleFields, User,
};
use crate::support::toast;

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(ItemTypePolicy::manage, ()).await?;

    let mut item_types = ItemType::ordered().await?;
    item_types.load_count(ItemType::items).await?;
    let uses = Item::property_uses().await?;

    Ok(inertia::render(
        "ItemTypes/Index",
        props! {
            itemTypes => item_types,
            propertyItemCounts => uses.values,
            severalValuesItemCounts => uses.several,
            linkValueItemCounts => uses.link_values,
            dateItemCounts => uses.dates,
            galleryImageCounts => uses.images,
            linkedTypeItemCounts => ItemLink::linked_types().await?,
            losingLinkCounts => ItemLink::losing_with_types().await?,
            entityTypes => EntityType::ordered().await?,
            sharedProperties => SharedProperty::ordered().await?,
        },
    ))
}

/// A new type with its properties, its header and its layout. The wizard also sends it after its first step, as a live
/// validation of the name fields only.
#[laravel::input]
#[validate(authorize(ItemTypePolicy::manage))]
pub struct StoreItemType {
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
        unique(ItemType::slug).message("errors.slug_taken")
    )]
    slug: String,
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
    layout: Option<LayoutFields>,
}

pub async fn store(Valid(form): Valid<StoreItemType>) -> laravel::Result<Redirect> {
    let item_type = item_types::create(
        form.singular,
        form.plural,
        form.gender,
        form.slug,
        SentProperties {
            fields: form.properties,
            validation: form.validation,
        },
        form.header,
        form.layout,
    )
    .await?;

    toast::success_naming("item_types.created", &item_type.plural)?;

    Ok(Redirect::to("/item-types"))
}

#[laravel::input]
#[validate(authorize(ItemTypePolicy::manage))]
pub struct UpdateItemType {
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
        unique(ItemType::slug, ignore = route).message("errors.slug_taken")
    )]
    slug: String,
}

pub async fn update(mut item_type: ItemType, Valid(form): Valid<UpdateItemType>) -> laravel::Result<Redirect> {
    update!(item_type {
        singular: form.singular,
        plural: form.plural,
        gender: form.gender,
        slug: form.slug,
    })
    .await?;

    toast::success_naming("item_types.saved", &item_type.plural)?;

    Ok(Redirect::to("/item-types"))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, item_type: ItemType) -> laravel::Result<Redirect> {
    user.authorize(ItemTypePolicy::manage, ()).await?;

    let name = item_type.plural.clone();
    item_types::delete(item_type).await?;

    toast::success_naming("item_types.deleted", &name)?;

    Ok(Redirect::to("/item-types"))
}

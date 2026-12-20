use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Gender, ItemType, ItemTypePolicy, PropertyFields, User};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(ItemTypePolicy::manage, ()).await?;

    Ok(inertia::render(
        "ItemTypes/Index",
        props! { itemTypes => ItemType::ordered().await? },
    ))
}

/// A new type with its properties. The wizard also sends it after its first step, as a live validation of the name
/// fields only.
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
        regex(r"\A[a-z0-9]+(?:-[a-z0-9]+)*\z").message("errors.slug_format"),
        unique(ItemType::slug).message("errors.slug_taken")
    )]
    slug: String,
    #[validate(
        required.message("errors.properties_required"),
        max_items(100).message("errors.invalid")
    )]
    properties: Vec<PropertyFields>,
}

pub async fn store(Valid(form): Valid<StoreItemType>) -> laravel::Result<Redirect> {
    let StoreItemType {
        singular,
        plural,
        gender,
        slug,
        properties,
    } = form;
    let position = ItemType::next_position().await?;

    let item_type = db::transaction(async move |_| {
        let item_type = create!(ItemType {
            singular,
            plural,
            gender,
            slug,
            position,
        })
        .await?;
        item_type.save_properties(properties).await?;

        Ok(item_type)
    })
    .await?;

    inertia::flash(
        "toast",
        json!({
            "type": "success",
            "message": "item_types.created",
            "params": { "name": item_type.plural },
        }),
    )?;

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
        regex(r"\A[a-z0-9]+(?:-[a-z0-9]+)*\z").message("errors.slug_format"),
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

    inertia::flash(
        "toast",
        json!({ "type": "success", "message": "item_types.saved", "params": { "name": item_type.plural } }),
    )?;

    Ok(Redirect::to("/item-types"))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, item_type: ItemType) -> laravel::Result<Redirect> {
    user.authorize(ItemTypePolicy::manage, ()).await?;

    let name = item_type.plural.clone();
    item_type.delete().await?;

    inertia::flash(
        "toast",
        json!({ "type": "success", "message": "item_types.deleted", "params": { "name": name } }),
    )?;

    Ok(Redirect::to("/item-types"))
}

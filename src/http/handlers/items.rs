use std::slice;

use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::validation::ValidRequest;
use serde_json::Value;

use crate::actions::images::ImageChange;
use crate::actions::items;
use crate::models::{
    Entity, EntityType, Item, ItemPolicy, ItemType, ItemTypeProperty, List, ListPreference, ShownLinks, User,
    entity_ids,
};
use crate::support::{forms, pagination, way_back};

/// A new item. Its values are checked against its type's properties by `actions::items`.
#[laravel::input]
#[validate(authenticated)]
pub struct StoreItem {
    #[validate(required.message("errors.required"), invalid = "errors.invalid")]
    item_type_id: Ulid,
    /// An object, or the same as JSON text along with a file.
    #[serde(default)]
    values: Value,
    /// The values to save even if they aren't in the format of their property: see `SentValues::accepted`.
    #[serde(default)]
    accept_format: Vec<String>,
    #[validate(invalid = "errors.image_type")]
    image: Option<UploadedFile>,
    /// One of the user's items, whose image the new one gets a copy of. A file wins over it.
    #[validate(invalid = "errors.invalid")]
    copy_image_from: Option<Ulid>,
    /// One of the user's items, whose images the galleries can have copies of.
    #[validate(invalid = "errors.invalid")]
    copy_galleries_from: Option<Ulid>,
    /// One of the user's items, whose links the new one can have, even to an item of a type that isn't offered.
    #[validate(invalid = "errors.invalid")]
    copy_links_from: Option<Ulid>,
}

/// Redirects to the list the form was opened from, that of its type or of every item, on the page that holds the new
/// item in the order the user chose. From the statistics, it goes back to them.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<StoreItem>,
) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let image = ImageChange::from_form(form.image, false).await?;
    let item = items::create(
        &user,
        form.item_type_id,
        forms::values(form.values, form.accept_format)?
            .by(&user)
            .copied_from(form.copy_galleries_from.or(form.copy_links_from)),
        image,
        form.copy_image_from,
    )
    .await?;
    // The page can open its form again on a copy of it.
    let links = ShownLinks::of(slice::from_ref(&item)).await?;
    inertia::flash("added", links.show(item.without_relations()))?;

    let type_page = item.item_type.page();
    let type_statistics = format!("/statistics/{}", item.item_type.slug);
    let opened_from = |pages: &[&str]| {
        request
            .header("referer")
            .and_then(|referer| way_back::to_one_of(pages, referer))
    };
    if let Some(statistics) = opened_from(&["/statistics", &type_statistics]) {
        return Ok(Redirect::to(statistics));
    }

    let from_type_page = opened_from(&[&type_page]).is_some();
    let (path, list, properties) = if from_type_page {
        (&*type_page, List::Items(item.item_type_id), &*item.item_type.properties)
    } else {
        ("/", List::Collection, &[] as &[ItemTypeProperty])
    };
    let order = ListPreference::order(&user, list, properties).await?;

    Ok(pagination::to_page(path, item.page(from_type_page, &order).await?))
}

/// The page of an item, for its owner, with its type and the entities and the items that it links to. Its form needs
/// every entity type.
pub async fn show(Authenticated(user): Authenticated<User>, item: Item) -> laravel::Result<Page> {
    user.authorize(ItemPolicy::manage, &item).await?;
    let item_type = ItemType::find_with_properties(item.item_type_id).await?;
    let linked_entities = Entity::linked_to(slice::from_ref(&item), slice::from_ref(&item_type)).await?;
    let links = ShownLinks::of(slice::from_ref(&item)).await?;

    Ok(inertia::render(
        "Items/Show",
        props! {
            item => links.show(item),
            itemType => item_type,
            entityTypes => EntityType::ordered().await?,
            linkedEntities => linked_entities,
            linkedItems => links.items,
        },
    ))
}

#[laravel::input]
#[validate(authorize(ItemPolicy::manage, route))]
pub struct UpdateItem {
    /// An object, or the same as JSON text along with a file.
    #[serde(default)]
    values: Value,
    /// The values to save even if they aren't in the format of their property: see `SentValues::accepted`.
    #[serde(default)]
    accept_format: Vec<String>,
    /// Without it nor `remove_image`, the item keeps its image; with both, the file wins.
    #[validate(invalid = "errors.image_type")]
    image: Option<UploadedFile>,
    #[serde(default)]
    remove_image: bool,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut item: Item,
    Valid(form): Valid<UpdateItem>,
) -> laravel::Result<Redirect> {
    let image = ImageChange::from_form(form.image, form.remove_image).await?;
    let values = forms::values(form.values, form.accept_format)?.by(&user);
    items::update(&mut item, values, image).await?;

    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authorize(ItemPolicy::manage, route))]
pub struct DestroyItem {
    /// The address of the list that the item's page was opened from, sent by that page alone.
    back: Option<String>,
}

/// Redirects to the list that the item was deleted from: the one the user was on or, from the page of the item, which is
/// gone, the one it was opened from. The page of an entity that the item uses is such a list for its cards only. An
/// address that isn't one of theirs leads to the list of its type.
pub async fn destroy(item: Item, input: ValidRequest<DestroyItem>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let item_type = ItemType::find_with_properties(item.item_type_id).await?;
    let type_page = item_type.page();
    let mut lists = vec!["/".to_owned(), type_page.clone()];
    if form.back.is_none() {
        lists.extend(Entity::pages(&entity_ids(&item_type.properties, &item.values)).await?);
    }
    items::delete(item).await?;

    let from = form.back.as_deref().or_else(|| request.header("referer"));
    let list = way_back::to_one_of(&lists, from.unwrap_or("/"));

    Ok(Redirect::to(list.unwrap_or(type_page)))
}

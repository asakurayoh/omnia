use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::url;
use laravel::validation::ValidRequest;
use serde_json::Value;

use crate::actions::images::ImageChange;
use crate::actions::items;
use crate::models::{Item, ItemPolicy, ItemTypeProperty, List, ListPreference, User};
use crate::support::{forms, pagination};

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
        forms::values(form.values, form.accept_format)?,
        image,
        form.copy_image_from,
    )
    .await?;
    // The page can open its form again on a copy of it.
    inertia::flash("added", item.without_relations())?;

    let type_page = format!("/collection/{}", item.item_type.slug);
    let opened_from = request
        .header("referer")
        .and_then(|referer| referer.split('?').next())
        .unwrap_or_default();
    let statistics = url::to("/statistics");
    if opened_from == statistics || opened_from.starts_with(&format!("{statistics}/")) {
        return Ok(Redirect::back());
    }

    let from_type_page = opened_from == url::to(&type_page);
    let (path, list, properties) = if from_type_page {
        (&*type_page, List::Items(item.item_type_id), &*item.item_type.properties)
    } else {
        ("/", List::Collection, &[] as &[ItemTypeProperty])
    };
    let order = ListPreference::order(&user, list, properties).await?;

    Ok(pagination::to_page(path, item.page(from_type_page, &order).await?))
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

pub async fn update(mut item: Item, Valid(form): Valid<UpdateItem>) -> laravel::Result<Redirect> {
    let image = ImageChange::from_form(form.image, form.remove_image).await?;
    items::update(&mut item, forms::values(form.values, form.accept_format)?, image).await?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, item: Item) -> laravel::Result<Redirect> {
    user.authorize(ItemPolicy::manage, &item).await?;
    items::delete(item).await?;

    Ok(Redirect::back())
}

use std::collections::HashMap;
use std::slice;

use laravel::http::UploadedFile;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::validation::ValidRequest;
use serde_json::Value;

use crate::actions::entities;
use crate::actions::images::ImageChange;
use crate::models::{
    Entity, EntityPolicy, EntityType, EntityTypePolicy, Item, ItemType, List, ListOrder, ListPreference, ListViews,
    PropertyFilters, SentFilters, SentOrder, ShownLinks, User,
};
use crate::support::{forms, pagination, way_back};

/// A page of a type's entities that match the filters of the address, for every signed-in user, in the address's order
/// or theirs, with those they link to, how many of the user's own items use each, and every entity type for their form.
/// Those who can delete them also get how many items of every user, and entities of each type, use each, which refuses
/// the deletion.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    mut entity_type: EntityType,
    Query(sent): Query<SentFilters>,
    Query(sent_order): Query<SentOrder>,
) -> laravel::Result<Response> {
    entity_type.load(EntityType::properties_in_order()).await?;
    let mut filters = PropertyFilters::read(&sent, &entity_type.properties).await?;
    let list = List::Entities(entity_type.id);
    let chosen = ListPreference::order(&user, list, &entity_type.properties).await?;
    let sort = ListOrder::of(&sent_order, chosen, list.default_order(), &entity_type.properties);
    let views = ListViews::of(&user, list, &entity_type.properties, &sent, &filters).await?;
    let entities = Entity::of(&entity_type, &filters, &sort.order)
        .await?
        .appends(views.query());
    if let Some(last_page) = pagination::past_the_end(&entities) {
        return Ok(last_page.into_response());
    }
    let mut linked_entities = Entity::linked_to_entities(entities.items(), &entity_type).await?;
    filters.name_entities(&mut linked_entities);
    let ids: Vec<Ulid> = entities.items().iter().map(|entity| entity.id).collect();
    let own_item_counts = Item::counts_by_entity(&ids, Some(&user)).await?;
    let (item_counts, entity_counts) = if user.can(EntityTypePolicy::manage, ()).await? {
        (
            Item::counts_by_entity(&ids, None).await?,
            Entity::counts_by_entity(&ids).await?,
        )
    } else {
        (HashMap::new(), HashMap::new())
    };

    Ok(inertia::render(
        "Entities/Index",
        props! {
            entityType => entity_type,
            entityTypes => EntityType::ordered().await?,
            entities,
            filters,
            sort,
            views,
            linkedEntities => linked_entities,
            ownItemCounts => own_item_counts,
            itemCounts => item_counts,
            entityCounts => entity_counts,
        },
    )
    .into_response())
}

#[laravel::query]
pub struct Tab {
    /// `entities` opens the list of the entities that link to it, before that of the items.
    tab: Option<String>,
}

/// The page of an entity whose type gives it one, for every signed-in user, with a page of their own items that use it,
/// or of the entities that link to it: those of the tab, or the only ones there are. The numbers are for the tabs and,
/// for those who can delete it, for what refuses the deletion.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    mut entity_type: EntityType,
    entity: Entity,
    Query(sent): Query<Tab>,
) -> laravel::Result<Response> {
    if !entity_type.has_page || entity.entity_type_id != entity_type.id {
        return Err(laravel::abort(404));
    }

    let ids = [entity.id];
    let own_item_counts = Item::counts_by_entity(&ids, Some(&user)).await?;
    let entity_counts = Entity::counts_by_entity(&ids).await?;
    let shows_entities =
        !entity_counts.is_empty() && (own_item_counts.is_empty() || sent.tab.as_deref() == Some("entities"));
    let (items, entities) = if shows_entities {
        (None, Some(entity.naming().await?.appends([("tab", "entities")])))
    } else if own_item_counts.is_empty() {
        (None, None)
    } else {
        (Some(Item::associated_with(&user, entity.id).await?), None)
    };
    let past_the_end = items.as_ref().and_then(pagination::past_the_end);
    if let Some(last_page) = past_the_end.or_else(|| entities.as_ref().and_then(pagination::past_the_end)) {
        return Ok(last_page.into_response());
    }

    entity_type.load(EntityType::properties_in_order()).await?;
    let entity_types = EntityType::ordered().await?;
    let item_types = ItemType::ordered().await?;
    let mut shown = vec![entity.clone()];
    shown.extend(entities.iter().flat_map(|entities| entities.items().iter().cloned()));
    let linked_entities = Entity::linked_to_all(
        (items.as_ref().map_or(&[], |items| items.items()), &item_types),
        (&shown, &entity_types),
    )
    .await?;
    let links = ShownLinks::of(items.as_ref().map_or(&[], |items| items.items())).await?;
    let items = items.map(|items| items.map(|item| links.show(item)));
    let item_counts = if user.can(EntityTypePolicy::manage, ()).await? {
        Item::counts_by_entity(&ids, None).await?
    } else {
        HashMap::new()
    };

    Ok(inertia::render(
        "Entities/Show",
        props! {
            entity,
            entityType => entity_type,
            entityTypes => entity_types,
            itemTypes => item_types,
            linkedEntities => linked_entities,
            linkedItems => links.items,
            items,
            entities,
            ownItemCounts => own_item_counts,
            itemCounts => item_counts,
            entityCounts => entity_counts,
        },
    )
    .into_response())
}

/// A new entity. Its values are checked against its type's properties by `actions::entities`.
#[laravel::input]
#[validate(authenticated)]
pub struct StoreEntity {
    #[validate(required.message("errors.required"), invalid = "errors.invalid")]
    entity_type_id: Ulid,
    /// An object, or the same as JSON text along with a file.
    #[serde(default)]
    values: Value,
    /// The values to save even if they aren't in the format of their property: see `SentValues::accepted`.
    #[serde(default)]
    accept_format: Vec<String>,
    #[validate(invalid = "errors.image_type")]
    image: Option<UploadedFile>,
    /// An entity of the type, whose image the new one gets a copy of. A file wins over it.
    #[validate(invalid = "errors.invalid")]
    copy_image_from: Option<Ulid>,
    /// An entity of the type, whose images the galleries can have copies of.
    #[validate(invalid = "errors.invalid")]
    copy_galleries_from: Option<Ulid>,
    /// Add it even when another one has the same title.
    #[serde(default)]
    accept_duplicate: bool,
}

/// Then the list opens on the page that holds the new entity, in the order the user chose. An item's form, which adds
/// one without leaving, asks for JSON and gets the entity.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<StoreEntity>,
) -> laravel::Result<Response> {
    let (form, request) = input.into_parts();
    let image = ImageChange::from_form(form.image, false).await?;
    let entity = entities::create(
        form.entity_type_id,
        forms::values(form.values, form.accept_format)?
            .by(&user)
            .copied_from(form.copy_galleries_from),
        image,
        form.copy_image_from,
        form.accept_duplicate,
    )
    .await?;
    if request.wants_json() {
        return Ok(Json(entity).into_response());
    }
    // The page can open its form again on a copy of it.
    inertia::flash("added", entity.without_relations())?;

    let list = List::Entities(entity.entity_type_id);
    let order = ListPreference::order(&user, list, &entity.entity_type.properties).await?;

    Ok(pagination::to_page(&entity.entity_type.page(), entity.page(&order).await?).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateEntity {
    /// An object, or the same as JSON text along with a file.
    #[serde(default)]
    values: Value,
    /// The values to save even if they aren't in the format of their property: see `SentValues::accepted`.
    #[serde(default)]
    accept_format: Vec<String>,
    /// Without it nor `remove_image`, the entity keeps its image; with both, the file wins.
    #[validate(invalid = "errors.image_type")]
    image: Option<UploadedFile>,
    #[serde(default)]
    remove_image: bool,
    /// Save it even when another one has the same title.
    #[serde(default)]
    accept_duplicate: bool,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut entity: Entity,
    Valid(form): Valid<UpdateEntity>,
) -> laravel::Result<Redirect> {
    let image = ImageChange::from_form(form.image, form.remove_image).await?;
    entities::update(
        &mut entity,
        forms::values(form.values, form.accept_format)?.by(&user),
        image,
        form.accept_duplicate,
    )
    .await?;

    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authorize(EntityPolicy::delete, route))]
pub struct DestroyEntity {
    /// The address of the list that the entity's page was opened from, sent by that page alone.
    back: Option<String>,
}

/// Redirects to the list of its type, as the user left it: on its page, or before they opened that of the entity.
pub async fn destroy(entity: Entity, input: ValidRequest<DestroyEntity>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let type_page = EntityType::find_or_fail(entity.entity_type_id).await?.page();
    entities::delete(entity).await?;

    let from = form.back.as_deref().or_else(|| request.header("referer"));
    let list = way_back::to_one_of(slice::from_ref(&type_page), from.unwrap_or_default());

    Ok(Redirect::to(list.unwrap_or(type_page)))
}

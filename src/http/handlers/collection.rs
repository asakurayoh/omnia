use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::str::Ulid;

use crate::models::{
    Entity, EntityType, Item, ItemType, ItemTypeProperty, LinkedEntity, List, ListOrder, ListPreference, ListViews,
    PropertyFilters, SentFilters, SentOrder, ShownLinks, User,
};
use crate::support::pagination;

#[laravel::query]
pub struct Filters {
    /// An entity's id. A text, since an invalid one would be ignored rather than seen.
    entity: Option<String>,
}

/// A page of the user's items, of every type, only those that use an entity when `?entity=` has its id. An id that
/// isn't one, or an old one, leads to every item.
#[laravel::auth::page(home)]
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<Filters>,
    Query(order): Query<SentOrder>,
) -> laravel::Result<Response> {
    let Some(id) = filters.entity else {
        return render(&user, None, None, &order).await;
    };
    let entity = match id.parse::<Ulid>() {
        Ok(id) => Entity::query().find(id).await?,
        Err(_) => None,
    };

    match entity {
        Some(entity) => render(&user, None, Some(entity), &order).await,
        None => Ok(Redirect::to("/").into_response()),
    }
}

/// A page of the user's items, in the order of the address or else in the one they chose, with whether they see them as
/// cards or as a grid, their entities, and the item types they can add and the entity types these link to, which
/// everyone needs, not only those who manage them. With `of_type`, only the items of that type that match the filters
/// sent for its properties; every item has no such filter nor view, as the types don't have the same properties. With
/// `entity`, only those that use it.
pub(super) async fn render(
    user: &User,
    of_type: Option<(&ItemType, &SentFilters)>,
    entity: Option<Entity>,
    sent_order: &SentOrder,
) -> laravel::Result<Response> {
    let item_types = ItemType::ordered().await?;
    let item_type_id = of_type.map(|(item_type, _)| item_type.id);
    let mut filters = PropertyFilters::default();
    let mut list = List::Collection;
    let mut views = ListViews::default();
    // Every item has no order of its own properties either.
    let mut properties: &[ItemTypeProperty] = &[];
    if let Some((shown, sent)) = of_type
        && let Some(item_type) = item_types.iter().find(|item_type| item_type.id == shown.id)
    {
        filters = PropertyFilters::read(sent, &item_type.properties).await?;
        list = List::Items(item_type.id);
        properties = &item_type.properties;
        views = ListViews::of(user, list, properties, sent, &filters).await?;
    }
    let (chosen, display) = ListPreference::order_and_display(user, list, properties).await?;
    let sort = ListOrder::of(sent_order, chosen, list.default_order(), properties);
    let items = Item::of(
        user,
        item_type_id,
        entity.as_ref().map(|entity| entity.id),
        &filters,
        &sort.order,
    )
    .await?
    .appends(views.query());
    if let Some(last_page) = pagination::past_the_end(&items) {
        return Ok(last_page.into_response());
    }

    let mut linked_entities = Entity::linked_to(items.items(), &item_types).await?;
    filters.name_entities(&mut linked_entities);
    if let Some(Entity { id, title, .. }) = &entity {
        linked_entities
            .entry(*id)
            .or_insert_with(|| LinkedEntity::named(title.clone()));
    }

    let links = ShownLinks::of(items.items()).await?;
    let items = items.map(|item| links.show(item));

    Ok(inertia::render(
        "Collection",
        props! {
            itemTypeId => item_type_id,
            entity,
            itemTypes => item_types,
            entityTypes => EntityType::ordered().await?,
            linkedEntities => linked_entities,
            linkedItems => links.items,
            items,
            filters,
            sort,
            display,
            views,
        },
    )
    .into_response())
}

use laravel::inertia::{self, Prop, Props, props};
use laravel::prelude::*;
use laravel::task;
use serde_json::{Value, json};

use super::dev_toolbar::CHOICE;
use crate::actions::{gravatar, setup};
use crate::config::dev_toolbar::DevToolbar;
use crate::http::handlers::login_codes;
use crate::models::{EntityType, IsbnRanges, IsbnTable, Item, ItemType, Setting, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let settings = Setting::current().await?;
        let user: Option<User> = request.user().await?;
        let has_assistants = user.is_some() && settings.assistants_enabled;
        let dev_toolbar = dev_toolbar(request, &settings, user.is_some()).await?;
        let (user, collection_menu, has_entity_types, isbn_ranges) = match &user {
            Some(user) => {
                let (user, menu, has_entity_types, ranges) = task::try_join!(
                    user_props(user),
                    collection_menu(user),
                    EntityType::query().exists(),
                    isbn_ranges(),
                )?;

                (Some(user), menu, has_entity_types, Some(ranges))
            }
            None => (None, Vec::new(), false, None),
        };

        Ok(props! {
            locale => settings.locale,
            auth => json!({ "user": user }),
            collectionMenu => collection_menu,
            hasAssistants => has_assistants,
            hasEntityTypes => has_entity_types,
            if let Some(ranges) = isbn_ranges {
                isbnRanges => ranges,
            }
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            devToolbar => dev_toolbar,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

/// Only what pages need about the signed-in user, with the names of every permission their roles give them.
async fn user_props(user: &User) -> laravel::Result<Value> {
    let permissions = user.permission_names().await?;

    Ok(json!({
        "id": user.id,
        "name": user.name,
        "email": user.email,
        "theme": user.theme,
        "picture": user.picture,
        "image": serde_json::to_value(user)?["image"],
        "image_crop": user.image_crop,
        "gravatar": gravatar::address(user),
        "permissions": permissions,
    }))
}

/// Where the hyphens of an ISBN go. The browser keeps this table, until an update replaces it: its key then changes.
async fn isbn_ranges() -> laravel::Result<Prop> {
    let version = IsbnTable::version().await?;

    Ok(inertia::once(IsbnRanges::current)
        .once_as(format!("isbnRanges:{version}"))
        .until(7.days()))
}

/// The pages of My collection: the item types, in the administrators' order, with how many items of each the user has.
/// It isn't named `itemTypes`, a prop of some pages, which would replace it there.
async fn collection_menu(user: &User) -> laravel::Result<Vec<Value>> {
    let (counts, item_types) = task::try_join!(Item::counts_by_type(user), ItemType::in_order().get())?;

    Ok(item_types
        .iter()
        .map(|item_type| {
            json!({
                "plural": item_type.plural,
                "slug": item_type.slug,
                "count": counts.get(&item_type.id).copied().unwrap_or(0),
            })
        })
        .collect())
}

/// What the dev toolbar needs, only where it's enabled: elsewhere its routes don't exist, and it stays hidden.
async fn dev_toolbar(request: &Request, settings: &Setting, signed_in: bool) -> laravel::Result<Option<Value>> {
    let config = laravel::config();
    if !DevToolbar::enabled(&config) {
        return Ok(None);
    }

    let installed = setup::completed().await?;
    let users = if installed && !signed_in {
        User::by_name().await?
    } else {
        Vec::new()
    };

    let session = request.session().ok();

    Ok(Some(json!({
        "installed": installed,
        "google": settings.has_google(),
        "mailpitUrl": DevToolbar::mailpit_url(&config),
        "loginEmail": session.and_then(|session| session.get::<String>(login_codes::EMAIL)),
        "choice": session.and_then(|session| session.get::<String>(CHOICE)),
        "users": users
            .iter()
            .map(|user| json!({ "id": user.id, "name": user.name, "email": user.email }))
            .collect::<Vec<_>>(),
    })))
}

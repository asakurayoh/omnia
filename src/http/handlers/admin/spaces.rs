use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::http::Method;
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, invalid};
use serde_json::{Value, json};

use crate::actions::memberships::{self, Overview};
use crate::actions::spaces::{self, Choices, Refused};
use crate::models::{ManagerRequest, Space, User};
use crate::rules;
use crate::support::addresses::{
    ADMIN_SPACE, ADMIN_SPACE_CLOSURE, ADMIN_SPACE_DELETION, ADMIN_SPACE_MANAGER, ADMIN_SPACE_REQUEST,
    ADMIN_SPACE_VISIT, ADMIN_SPACES,
};
use crate::support::dates;
use crate::support::locale::Locale;

pub async fn index() -> laravel::Result<Page> {
    let spaces = Space::query().order_by(Space::name).order_by(Space::id).get().await?;
    let overviews = memberships::overviews(&spaces).await?;
    head::merge(Head::new().title(lang::get!("Spaces")));

    Ok(inertia::render(
        "Admin/Spaces/Index",
        props! {
            spaces => spaces
                .iter()
                .zip(&overviews)
                .map(|(space, overview)| for_page(space, overview))
                .collect::<Vec<_>>(),
        },
    ))
}

pub async fn create() -> Page {
    head::merge(Head::new().title(lang::get!("Create a space")));

    inertia::render("Admin/Spaces/Create", ())
}

#[laravel::input]
#[validate(authenticated, rules = first_manager)]
pub struct SpaceForm {
    #[validate(required.message("Fill in this field."), rules::OneLine)]
    name: String,
    #[transform(lowercase)]
    #[validate(
        bail,
        required.message("Fill in this field."),
        regex(r"\A[a-z0-9][a-z0-9-]{0,38}[a-z0-9]\z").message("Use 2 to 40 characters: letters without accents, digits and hyphens. A hyphen can't come first or last.")
    )]
    address: String,
    #[validate(required.message("Choose a language."), invalid = "Choose a language.")]
    language: Locale,
    /// Only for a new space.
    manager_email: Option<String>,
}

async fn first_manager(_form: &SpaceForm, request: &Request, rules: Rules) -> laravel::Result<Rules> {
    if *request.method() != Method::POST {
        return Ok(rules);
    }
    let required = Rule::required().message("Fill in this field.");

    Ok(rules.field(
        "manager_email",
        [Rule::bail(), required].into_iter().chain(rules::address()),
    ))
}

impl From<SpaceForm> for Choices {
    fn from(form: SpaceForm) -> Self {
        Self {
            name: form.name,
            address: form.address,
            language: form.language,
        }
    }
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<SpaceForm>) -> laravel::Result<Redirect> {
    let manager_email = form.manager_email.clone().unwrap_or_default();
    accept(spaces::create(&user, form.into(), &manager_email).await?)?;

    inertia::flash("toast", lang::get!("The space was created, and its manager invited."))?;

    Ok(Redirect::to(ADMIN_SPACES.path()))
}

pub async fn edit(space: Space) -> laravel::Result<Page> {
    let overviews = memberships::overviews(std::slice::from_ref(&space)).await?;
    head::merge(Head::new().title(lang::get!("Change a space")));

    Ok(inertia::render(
        "Admin/Spaces/Edit",
        props! { space => for_page(&space, &overviews[0]) },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    space: Space,
    Valid(form): Valid<SpaceForm>,
) -> laravel::Result<Redirect> {
    accept(spaces::change(&user, &space, form.into()).await?)?;

    inertia::flash("toast", lang::get!("The space was changed."))?;

    Ok(Redirect::to(ADMIN_SPACES.path()))
}

fn accept<T>(result: Result<T, Refused>) -> laravel::Result<T> {
    match result {
        Ok(value) => Ok(value),
        Err(Refused::Reserved) => {
            invalid!(address => lang::get!("This address is reserved. Choose another one."));
        }
        Err(Refused::Taken) => {
            invalid!(address => lang::get!("Another space has this address. Choose another one."));
        }
    }
}

fn for_page(space: &Space, overview: &Overview) -> Value {
    let id = space.id.to_string();
    let with_id = |_: &str| Some(id.as_str());

    json!({
        "id": id,
        "name": space.name,
        "address": space.address,
        "language": space.language,
        "state": space.state,
        "managers": overview.managers,
        "members": overview.members,
        "invitation": overview.invitation.as_ref().map(|invitation| json!({
            "email": invitation.email,
            "expiresAt": invitation.expires_at,
            "expired": invitation.is_expired(),
        })),
        "requests": overview.requests.iter().map(|request| request_for_page(space, request)).collect::<Vec<_>>(),
        "eraseOn": space.erase_at.map(|erase_at| dates::long(erase_at, Locale::current())),
        "canRestore": space.can_be_restored(),
        "links": {
            "edit": ADMIN_SPACE.with(with_id),
            "closure": ADMIN_SPACE_CLOSURE.with(with_id),
            "manager": ADMIN_SPACE_MANAGER.with(with_id),
            "deletion": ADMIN_SPACE_DELETION.with(with_id),
            "visit": ADMIN_SPACE_VISIT.with(with_id),
        },
    })
}

fn request_for_page(space: &Space, request: &ManagerRequest) -> Value {
    let (space, id) = (space.id.to_string(), request.id.to_string());

    json!({
        "id": id,
        "name": request.user.name,
        "asker": request.asker.name,
        "change": request.change,
        "refused": request.refused_at.is_some(),
        "decision": ADMIN_SPACE_REQUEST.with(|name| Some(if name == "space" { &space } else { &id })),
    })
}

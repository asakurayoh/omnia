use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::actions::spaces::{self, Choices, Refused};
use crate::models::{Space, User};
use crate::support::addresses::{ADMIN_SPACE, ADMIN_SPACE_CLOSURE, ADMIN_SPACE_DELETION, ADMIN_SPACES};
use crate::support::dates;
use crate::support::locale::Locale;

pub async fn index() -> laravel::Result<Page> {
    let spaces = Space::query().order_by(Space::name).order_by(Space::id).get().await?;
    head::merge(Head::new().title(lang::get!("Spaces")));

    Ok(inertia::render(
        "Admin/Spaces/Index",
        props! { spaces => spaces.iter().map(for_page).collect::<Vec<_>>() },
    ))
}

pub async fn create() -> Page {
    head::merge(Head::new().title(lang::get!("Create a space")));

    inertia::render("Admin/Spaces/Create", ())
}

#[laravel::input]
#[validate(authenticated)]
pub struct SpaceForm {
    #[validate(
        required.message("Fill in this field."),
        max_length(255).message("This text is too long.")
    )]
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
    accept(spaces::create(&user, form.into()).await?)?;

    inertia::flash("toast", lang::get!("The space was created."))?;

    Ok(Redirect::to(ADMIN_SPACES.path()))
}

pub async fn edit(space: Space) -> Page {
    head::merge(Head::new().title(lang::get!("Change a space")));

    inertia::render("Admin/Spaces/Edit", props! { space => for_page(&space) })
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

fn for_page(space: &Space) -> Value {
    let id = space.id.to_string();
    let with_id = |_: &str| Some(id.as_str());

    json!({
        "id": id,
        "name": space.name,
        "address": space.address,
        "language": space.language,
        "state": space.state,
        "eraseOn": space.erase_at.map(|erase_at| dates::long(erase_at, Locale::current())),
        "canRestore": space.can_be_restored(),
        "links": {
            "edit": ADMIN_SPACE.with(with_id),
            "closure": ADMIN_SPACE_CLOSURE.with(with_id),
            "deletion": ADMIN_SPACE_DELETION.with(with_id),
        },
    })
}

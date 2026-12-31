use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::validation::{Field, Rule, RuleError, Rules, ValidationRule, invalid};
use serde::Deserialize;
use serde_json::{Value, json};
use tenancy::prelude::*;

use crate::actions::item_types::{self, Choices, Refused};
use crate::models::{Gender, ItemType, Space, User};
use crate::rules;
use crate::support::addresses::{FIELDS, ITEM_TYPE, ITEM_TYPE_ORDER, ITEM_TYPES, NEW_ITEM_TYPE};
use crate::support::icons;
use crate::support::locale::Locale;

pub async fn index(space: Current<Space>) -> laravel::Result<Page> {
    let types = item_types::all(&space).await?;
    head::merge(Head::new().title(lang::get!("Item types")));

    Ok(inertia::render(
        "Spaces/ItemTypes/Index",
        props! {
            types => types
                .iter()
                .map(|item_type| json!({
                    "id": item_type.id,
                    "name": item_type.plural_name,
                    "address": item_type.address,
                    "icon": item_type.icon,
                    "fields": item_type.places.count(),
                    "link": ITEM_TYPE.in_space_with(&space, item_type.id),
                    "fieldsLink": FIELDS.in_space_with(&space, item_type.id),
                }))
                .collect::<Vec<Value>>(),
            links => json!({
                "create": NEW_ITEM_TYPE.in_space(&space),
                "order": ITEM_TYPE_ORDER.in_space(&space),
            }),
        },
    ))
}

pub async fn create(space: Current<Space>) -> Page {
    head::merge(Head::new().title(lang::get!("Create an item type")));

    inertia::render(
        "Spaces/ItemTypes/Create",
        props! {
            icons => icons::all(),
            hasGender => has_gender(),
            list => ITEM_TYPES.in_space(&space),
        },
    )
}

#[derive(Deserialize)]
pub struct ItemTypeParams {
    pub r#type: Ulid,
}

#[laravel::input]
#[validate(authenticated, rules = gender)]
pub struct ItemTypeForm {
    #[validate(bail, required.message("Fill in this field."), max_length(100).message("This text is too long."), rules::OneLine)]
    plural_name: String,
    #[validate(bail, required.message("Fill in this field."), max_length(100).message("This text is too long."), rules::OneLine)]
    singular_name: String,
    #[transform(lowercase)]
    #[validate(bail, required.message("Fill in this field."), rules::PathSegment)]
    address: String,
    #[validate(invalid = "Choose a gender.")]
    gender: Option<Gender>,
    #[validate(bail, required.message("Choose an icon."), KnownIcon)]
    icon: String,
}

async fn gender(_form: &ItemTypeForm, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
    if !has_gender() {
        return Ok(rules);
    }

    Ok(rules.field("gender", [Rule::required().message("Choose a gender.")]))
}

/// Whether the names have a gender: a page of a space is in its language.
fn has_gender() -> bool {
    Locale::current() == Locale::Fr
}

struct KnownIcon;

impl ValidationRule for KnownIcon {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let name = field.value.and_then(|value| value.as_str()).unwrap_or_default();

        icons::title(name)
            .map(drop)
            .ok_or_else(|| field.reject("Choose an icon."))
    }
}

impl From<ItemTypeForm> for Choices {
    fn from(form: ItemTypeForm) -> Self {
        Self {
            plural_name: form.plural_name,
            singular_name: form.singular_name,
            address: form.address,
            gender: form.gender,
            icon: form.icon,
        }
    }
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    space: Current<Space>,
    Valid(form): Valid<ItemTypeForm>,
) -> laravel::Result<Redirect> {
    let created = item_types::create(&user, &space, form.into()).await?;

    done(&space, created.map(drop), lang::get!("The item type was created."))
}

pub async fn edit(space: Current<Space>, Params(params): Params<ItemTypeParams>) -> laravel::Result<Response> {
    let Some(item_type) = item_types::find(&space, params.r#type).await? else {
        return Ok(gone(&space)?.into_response());
    };
    head::merge(Head::new().title(lang::get!("Change an item type")));

    let page = inertia::render(
        "Spaces/ItemTypes/Edit",
        props! {
            itemType => for_form(&item_type),
            icons => icons::all(),
            hasGender => has_gender(),
            action => ITEM_TYPE.in_space_with(&space, item_type.id),
            list => ITEM_TYPES.in_space(&space),
        },
    );

    Ok(page.into_response())
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    space: Current<Space>,
    Params(params): Params<ItemTypeParams>,
    Valid(form): Valid<ItemTypeForm>,
) -> laravel::Result<Redirect> {
    let changed = item_types::change(&user, &space, params.r#type, form.into()).await?;

    done(&space, changed, lang::get!("The item type was changed."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    space: Current<Space>,
    Params(params): Params<ItemTypeParams>,
) -> laravel::Result<Redirect> {
    let deleted = item_types::delete(&user, &space, params.r#type).await?;

    done(&space, deleted, lang::get!("The item type was deleted."))
}

fn for_form(item_type: &ItemType) -> Value {
    json!({
        "pluralName": item_type.plural_name,
        "singularName": item_type.singular_name,
        "address": item_type.address,
        "gender": item_type.gender,
        "icon": item_type.icon,
    })
}

fn done(space: &Space, result: Result<(), Refused>, message: String) -> laravel::Result<Redirect> {
    match result {
        Ok(()) => {
            inertia::flash("toast", message)?;
            Ok(Redirect::to(ITEM_TYPES.in_space(space)))
        }
        Err(Refused::Gone) => gone(space),
        Err(Refused::Taken) => {
            invalid!(address => lang::get!("Another item type has this address. Choose another one."));
        }
    }
}

/// Someone else may have deleted the type since the page was opened.
pub fn gone(space: &Space) -> laravel::Result<Redirect> {
    inertia::flash("toast", lang::get!("This item type no longer exists."))?;

    Ok(Redirect::to(ITEM_TYPES.in_space(space)))
}

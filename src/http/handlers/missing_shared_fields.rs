//! The shared fields that an item type doesn't have, to add one of them.

use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, props};
use laravel::lang;
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::validation::invalid;
use serde_json::{Value, json};
use tenancy::prelude::*;

use crate::actions::item_types::fields::Refused;
use crate::actions::item_types::shared_fields;
use crate::http::handlers::fields::{done, for_list, types_using};
use crate::http::handlers::item_types::{ItemTypeParams, gone as type_gone};
use crate::models::{Space, User};
use crate::support::addresses::{FIELDS, MISSING_SHARED_FIELDS, SHARED_FIELDS};

pub async fn index(space: Current<Space>, Params(params): Params<ItemTypeParams>) -> laravel::Result<Response> {
    let Some((item_type, fields)) = shared_fields::missing_from(&space, params.r#type).await? else {
        return Ok(type_gone(&space)?.into_response());
    };
    head::merge(Head::new().title(lang::get!("Add a shared field")));

    let page = inertia::render(
        "Spaces/Fields/AddShared",
        props! {
            itemType => &item_type.plural_name,
            fields => fields
                .iter()
                .map(|field| {
                    let mut choice = for_list(field);
                    choice["types"] = json!(types_using(field));
                    choice["canBeRequired"] = json!(field.kind.can_be_required());
                    choice
                })
                .collect::<Vec<Value>>(),
            action => MISSING_SHARED_FIELDS.in_space_with(&space, item_type.id),
            list => FIELDS.in_space_with(&space, item_type.id),
            sharedFields => SHARED_FIELDS.in_space(&space),
        },
    );

    Ok(page.into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct SharedFieldChoice {
    #[validate(required.message("Choose a field."), invalid = "Choose a field.")]
    field: Option<Ulid>,
    #[serde(default)]
    required: bool,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    space: Current<Space>,
    Params(params): Params<ItemTypeParams>,
    Valid(form): Valid<SharedFieldChoice>,
) -> laravel::Result<Redirect> {
    let id = form.field.or_abort(422)?;
    let added = shared_fields::add(&user, &space, params.r#type, id, form.required).await?;
    if let Err(Refused::Taken { item_type, field }) = added {
        invalid!(field => lang::get!(
            "The field “:field” of “:item_type” has the same address. Change one of the two first.",
            field = field,
            item_type = item_type
        ));
    }

    done(&space, params.r#type, added, lang::get!("The field was added."))
}

use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::prelude::*;
use laravel::str::Ulid;
use serde::Deserialize;
use serde_json::{Value, json};
use tenancy::prelude::*;

use crate::actions::item_types::fields::Refused;
use crate::actions::item_types::shared_fields;
use crate::http::handlers::fields::{FieldForm, explain, for_form, for_list, type_names};
use crate::models::{Space, User};
use crate::support::addresses::{NEW_SHARED_FIELD, SHARED_FIELD, SHARED_FIELDS};
use crate::support::field_kinds;

pub async fn index(space: Current<Space>) -> laravel::Result<Page> {
    let fields = shared_fields::all(&space).await?;
    head::merge(Head::new().title(lang::get!("Shared fields")));

    Ok(inertia::render(
        "Spaces/SharedFields/Index",
        props! {
            fields => fields
                .iter()
                .map(|field| {
                    let mut row = for_list(field);
                    row["types"] = json!(type_names(field));
                    row["link"] = json!(SHARED_FIELD.in_space_with(&space, field.id));
                    row
                })
                .collect::<Vec<Value>>(),
            create => NEW_SHARED_FIELD.in_space(&space),
        },
    ))
}

pub async fn create(space: Current<Space>) -> Page {
    head::merge(Head::new().title(lang::get!("Create a shared field")));

    inertia::render(
        "Spaces/SharedFields/Create",
        props! {
            kinds => field_kinds::all(),
            list => SHARED_FIELDS.in_space(&space),
        },
    )
}

#[derive(Deserialize)]
pub struct SharedFieldParams {
    field: Ulid,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    space: Current<Space>,
    Valid(form): Valid<FieldForm>,
) -> laravel::Result<Redirect> {
    let kind = form.kind.or_abort(422)?;
    shared_fields::create(&user, &space, kind, form.into()).await?;

    done(&space, Ok(()), lang::get!("The shared field was created."))
}

pub async fn edit(space: Current<Space>, Params(params): Params<SharedFieldParams>) -> laravel::Result<Response> {
    let Some(field) = shared_fields::find(&space, params.field).await? else {
        return Ok(done(&space, Err(Refused::Gone), String::new())?.into_response());
    };
    head::merge(Head::new().title(lang::get!("Change a shared field")));

    let page = inertia::render(
        "Spaces/SharedFields/Edit",
        props! {
            field => for_form(&field),
            sharedBy => type_names(&field),
            kinds => [field_kinds::describe(field.kind)],
            action => SHARED_FIELD.in_space_with(&space, field.id),
            list => SHARED_FIELDS.in_space(&space),
        },
    );

    Ok(page.into_response())
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    space: Current<Space>,
    Params(params): Params<SharedFieldParams>,
    Valid(form): Valid<FieldForm>,
) -> laravel::Result<Redirect> {
    let changed = shared_fields::change(&user, &space, params.field, form.into()).await?;

    done(&space, changed, lang::get!("The field was changed."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    space: Current<Space>,
    Params(params): Params<SharedFieldParams>,
) -> laravel::Result<Redirect> {
    let deleted = shared_fields::delete(&user, &space, params.field).await?;

    done(&space, deleted, lang::get!("The field was deleted."))
}

/// Go back to the list, with what happened.
fn done(space: &Space, result: Result<(), Refused>, message: String) -> laravel::Result<Redirect> {
    let message = match result {
        Ok(()) => message,
        Err(refused) => explain(refused)?,
    };
    inertia::flash("toast", message)?;

    Ok(Redirect::to(SHARED_FIELDS.in_space(space)))
}

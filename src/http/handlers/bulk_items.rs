use std::collections::{BTreeSet, HashMap};

use laravel::prelude::*;
use laravel::str::Ulid;
use serde_json::Value;

use crate::actions::items::{self, PropertyAction, PropertyEdit};
use crate::models::{AtOnce, SentValues, User};

/// The same change to one property of several items of the user, checked by `actions::items`.
#[laravel::input]
#[validate(authenticated)]
pub struct UpdateBulkItems {
    #[validate(required.message("errors.required"), AtOnce, invalid = "errors.invalid")]
    ids: Vec<Ulid>,
    /// A property of their type, or a shared one that each of their types uses.
    #[validate(required.message("errors.required"), invalid = "errors.invalid")]
    property_id: Ulid,
    #[validate(required.message("errors.required"), invalid = "errors.invalid")]
    action: PropertyAction,
    #[serde(default)]
    value: Value,
    /// The values to save even if they aren't in the format of their property: see `SentValues::accepted`.
    #[serde(default)]
    accept_format: Vec<String>,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UpdateBulkItems>,
) -> laravel::Result<Redirect> {
    let value = match form.action {
        PropertyAction::Empty => Value::Null,
        PropertyAction::Add | PropertyAction::Replace => form.value,
    };
    let edit = PropertyEdit {
        property: form.property_id,
        action: form.action,
        values: SentValues {
            fields: HashMap::from([(form.property_id.to_string(), value)]),
            accepted: form.accept_format.into_iter().collect(),
            sender: None,
            copied_from: None,
        },
    };
    items::update_many(&user, &BTreeSet::from_iter(form.ids), edit).await?;

    Ok(Redirect::back())
}

/// Items by id, and nothing else.
#[laravel::input]
#[validate(authenticated)]
pub struct BulkItems {
    #[validate(required.message("errors.required"), AtOnce, invalid = "errors.invalid")]
    pub ids: Vec<Ulid>,
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<BulkItems>,
) -> laravel::Result<Redirect> {
    items::delete_many(&user, &BTreeSet::from_iter(form.ids)).await?;

    Ok(Redirect::back())
}

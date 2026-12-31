use laravel::auth::Authenticated;
use laravel::lang;
use laravel::prelude::*;
use tenancy::prelude::*;

use crate::actions::item_types::shared_fields;
use crate::http::handlers::fields::{FieldParams, done};
use crate::models::{Space, User};

/// Share a field of a type with the others.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    space: Current<Space>,
    Params(params): Params<FieldParams>,
) -> laravel::Result<Redirect> {
    let shared = shared_fields::share(&user, &space, params.r#type, params.field).await?;

    done(&space, params.r#type, shared, lang::get!("The field is now shared."))
}

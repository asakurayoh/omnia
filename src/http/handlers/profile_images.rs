use laravel::prelude::*;
use laravel::str::Ulid;

use crate::models::User;
use crate::support::reduced_images;

/// A reduced image of the signed-in user's own image: the route names no user, so nobody gets another's.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params((id, width)): Params<(Ulid, u32)>,
) -> laravel::Result<Response> {
    reduced_images::respond(user.image, id, width).await
}

use laravel::auth::Auth;
use laravel::prelude::*;

use crate::actions::dev;
use crate::http::handlers::dev::sign_in;
use crate::models::User;

/// Empty the application, fill it with the demo data and sign in as its administrator.
pub async fn store(auth: Auth<User>, session: Session, request: Request) -> laravel::Result<Redirect> {
    let demo = dev::fill_with_demo_data().await?;
    session.invalidate()?;

    sign_in(&auth, &demo, request.ip()).await
}

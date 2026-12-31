use laravel::auth::UserProvider;
use laravel::hash::PasswordHash;

use crate::models::User;

/// Finds the users for the session guard. `model::Users` can't: it requires a password.
#[derive(Default)]
pub struct Users;

impl UserProvider for Users {
    type User = User;

    async fn find(&self, id: &u64) -> laravel::Result<Option<User>> {
        User::find(*id).await
    }

    async fn find_for_login(&self, email: &str) -> laravel::Result<Option<User>> {
        User::query().filter(User::email.eq(email)).first().await
    }

    async fn update_password(&self, _user: &User, _password: &PasswordHash) -> laravel::Result<()> {
        Err(laravel::Error::msg("users don't have a password"))
    }

    async fn update_remember_token(&self, user: &User, token: &str) -> laravel::Result<()> {
        let current = user.remember_token.as_ref().map(|token| token.as_str().to_owned());

        laravel::db::connection("postgres")?
            .table("users")
            .filter(laravel::db::col("id").eq(user.id))
            .filter(laravel::db::col("remember_token").eq(current))
            .update(laravel::db::values! { remember_token: token })
            .await
            .map(drop)
    }
}

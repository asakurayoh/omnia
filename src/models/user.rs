use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Changes, Draft, Faker, Hooks, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::EmailChange;
use crate::support::locks;

/// Someone who can sign in, with a code sent by email. An account belongs to the whole installation.
#[model(connection = "postgres", hooks)]
pub struct User {
    pub id: u64,
    pub name: String,
    /// In lowercase: the database refuses anything else.
    pub email: String,
    #[default]
    pub superadmin: bool,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    /// Random, and renewed to end every session: see `auth_password`.
    #[serde(skip)]
    #[default]
    pub session_key: PasswordHash,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    /// Find the account with this address, whatever its capitals.
    pub async fn find_by_email(email: &str) -> laravel::Result<Option<Self>> {
        Self::query().filter(Self::email.eq(email.to_lowercase())).first().await
    }

    /// Until the end of the transaction, nobody else can take this address, nor leave it.
    pub async fn lock_address(email: &str) -> laravel::Result<()> {
        locks::hold(&format!("account:{email}")).await
    }
}

/// An address that someone just left stays theirs while they can undo the change. The database already keeps two
/// accounts from having the same address.
impl Hooks for User {
    async fn creating(user: &mut Draft<Self>) -> laravel::Result<()> {
        match user.get(User::email).map(|email| email.to_string()) {
            Some(email) => refuse_reserved(&email, None).await,
            None => Ok(()),
        }
    }

    async fn updating(&mut self, changes: &Changes<Self>) -> laravel::Result<()> {
        if changes.has(User::email) {
            refuse_reserved(&self.email, Some(self.id)).await?;
        }

        Ok(())
    }
}

/// Call it in a transaction, or the lock ends before the write.
async fn refuse_reserved(email: &str, user_id: Option<u64>) -> laravel::Result<()> {
    User::lock_address(email).await?;
    if EmailChange::reserves(email, user_id).await? {
        return Err(laravel::Error::msg(
            "this address is reserved for the account that just left it",
        ));
    }

    Ok(())
}

/// Written by hand, because the derive requires a password.
impl Authenticatable for User {
    type Id = u64;

    fn auth_id(&self) -> u64 {
        self.id
    }

    /// Nobody has a password. Laravel keeps a fingerprint of this value in the sessions and in the "Stay signed in"
    /// cookies, and refuses them once it changes: even a session written just after they were ended.
    fn auth_password(&self) -> Option<&PasswordHash> {
        Some(&self.session_key)
    }

    fn remember_token(&self) -> Option<&str> {
        self.remember_token.as_ref().map(RememberToken::as_str)
    }
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email().to_lowercase(),
        })
    }

    pub fn superadmin(self) -> Self {
        self.state(|user, _| user.superadmin(true))
    }
}

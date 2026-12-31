use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

/// Someone who can sign in, with a code sent by email. An account belongs to the whole installation.
#[model(connection = "postgres")]
pub struct User {
    pub id: u64,
    pub name: String,
    /// In lowercase: the database refuses anything else.
    pub email: String,
    #[default]
    pub superadmin: bool,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    /// Find the account with this address, whatever its capitals.
    pub async fn find_by_email(email: &str) -> laravel::Result<Option<Self>> {
        Self::query().filter(Self::email.eq(email.to_lowercase())).first().await
    }
}

/// Written by hand, because the derive requires a password.
impl Authenticatable for User {
    type Id = u64;

    fn auth_id(&self) -> u64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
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

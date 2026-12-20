use laravel::auth::social::Provider;
use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use spatie_permission::HasRoles;

use crate::models::permissions;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    /// Always empty: users sign in with Google or a one-time code, but `Authenticatable` needs the column.
    #[serde(skip)]
    pub password: Option<PasswordHash>,
    pub provider: Option<Provider>,
    pub provider_id: Option<String>,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    /// The user with this email address, which must already be lowercase.
    pub async fn find_by_email(email: &str) -> laravel::Result<Option<Self>> {
        Self::first_where(Self::email.eq(email)).await
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
        })
    }

    pub fn admin(self) -> Self {
        self.after_creating(|user| async move { user.assign_role(permissions::ADMIN).await })
    }
}

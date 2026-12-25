use laravel::auth::social::Provider;
use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use spatie_activitylog::{ActivityDraft, ActivityModel, LogOptions};
use spatie_permission::HasRoles;

use crate::models::{LogName, permissions};

/// The theme a user sees Omnia in. `System` follows the device's light or dark preference.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    /// Nobody signs in with it: users have Google or a one-time code. Each session and "remember me" cookie only works
    /// while this stays the same, so changing it ends them all (`actions::email_changes`). Empty until then.
    #[serde(skip)]
    pub password: Option<PasswordHash>,
    pub provider: Option<Provider>,
    pub provider_id: Option<String>,
    #[default]
    pub theme: Theme,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    /// Every user, by name.
    pub async fn by_name() -> laravel::Result<Vec<Self>> {
        Self::query().order_by(Self::name).get().await
    }

    /// The user with this email address, which must already be lowercase.
    pub async fn find_by_email(email: &str) -> laravel::Result<Option<Self>> {
        Self::first_where(Self::email.eq(email)).await
    }

    /// The user, whose row is locked until the transaction ends.
    pub async fn lock(id: u64) -> laravel::Result<Option<Self>> {
        Self::query().filter(Self::id.eq(id)).lock_for_update().first().await
    }

    /// The names of every permission the user's roles give them.
    pub async fn permission_names(&self) -> laravel::Result<Vec<String>> {
        Ok(self
            .get_all_permissions()
            .await?
            .into_iter()
            .map(|permission| permission.name)
            .collect())
    }
}

impl ActivityModel for User {
    // The email changes through a link or `user:email`, whose own entries (`actions::email_changes`) say more than a
    // column would.
    fn get_activitylog_options(&self) -> LogOptions {
        LogName::Users
            .options()
            .log_only(["name", "provider", "provider_id", "theme"])
    }

    // Who the user was then, even once renamed or under another address.
    fn before_activity_logged(&self, activity: &mut ActivityDraft, _event: &str) -> spatie_activitylog::Result<()> {
        activity.properties.insert("name".into(), self.name.clone().into());
        activity.properties.insert("email".into(), self.email.clone().into());

        Ok(())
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

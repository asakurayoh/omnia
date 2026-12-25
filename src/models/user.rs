use laravel::auth::social::Provider;
use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::stream::Stream;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use spatie_activitylog::{ActivityDraft, ActivityModel, LogOptions};
use spatie_permission::HasRoles;

use crate::models::{Image, ImageCrop, LogName, permissions};

/// The theme a user sees Omnia in. `System` follows the device's light or dark preference.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

/// The picture of a user on the button of the account menu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Picture {
    /// The user icon, the same for everyone.
    #[default]
    Icon,
    /// The one gravatar.com has for their email address, if any.
    Gravatar,
    /// The visible area of their own image.
    Image,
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
    #[default]
    pub picture: Picture,
    /// Kept while they show another picture, so that they can go back to it.
    #[serde(serialize_with = "Image::for_page")]
    pub image: Option<Image>,
    /// The visible area of `image`: they come and go together.
    pub image_crop: Option<ImageCrop>,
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

    /// The users with an image; read a page at a time.
    pub fn with_image() -> impl Stream<Item = laravel::Result<Self>> + Send + Unpin {
        Self::query().filter(Self::image.is_not_null()).lazy_by_id(100)
    }

    /// Who they are now, for the properties of an activity log entry about them.
    pub fn logged_identity(&self) -> Map<String, Value> {
        Map::from_iter([
            ("name".to_owned(), self.name.clone().into()),
            ("email".to_owned(), self.email.clone().into()),
        ])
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
    // `actions::profile_pictures` records a change of picture itself, with what happened to the image. The email
    // changes through a link or `user:email`, whose own entries (`actions::email_changes`) say more than a column
    // would.
    fn get_activitylog_options(&self) -> LogOptions {
        LogName::Users
            .options()
            .log_only(["name", "provider", "provider_id", "theme"])
    }

    // Who the user was then, even once renamed or under another address.
    fn before_activity_logged(&self, activity: &mut ActivityDraft, _event: &str) -> spatie_activitylog::Result<()> {
        activity.properties.extend(self.logged_identity());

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

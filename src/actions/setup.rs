//! The first steps of an installation, until its first superadmin exists.

use laravel::db;
use laravel::model::{create, update};
use laravel::str;

use crate::models::{Installation, User};
use crate::support::locale::Locale;

/// The token that the setup asks for. Without `replace`, it stays the same until it is used.
pub async fn token(replace: bool) -> laravel::Result<String> {
    if replace {
        // Without reading it: a token encrypted with a previous `APP_KEY` would fail every page...
        Installation::query().update().setup_token(None::<String>).await?;
    }

    locked(async |mut installation| {
        if installation.is_installed() {
            return Err(laravel::Error::msg("Omnia is already set up"));
        }
        if let Some(token) = &installation.setup_token {
            return Ok(token.to_string());
        }

        let token = str::random(40);
        update!(installation { setup_token: &token }).await?;

        Ok(token)
    })
    .await
}

/// Create the first superadmin, or return `None` when the token is wrong or the setup already done.
pub async fn install(token: &str, language: Locale, name: &str, email: &str) -> laravel::Result<Option<User>> {
    locked(async |mut installation| {
        let expected = installation.setup_token.as_ref();
        if installation.is_installed() || !expected.is_some_and(|expected| same(expected, token)) {
            return Ok(None);
        }

        update!(installation {
            setup_token: None::<String>,
            language: language,
            installed_at: laravel::now()
        })
        .await?;

        create!(User {
            name: name,
            email: email,
            superadmin: true
        })
        .await
        .map(Some)
    })
    .await
}

/// Run `action` while nobody else can change the installation.
async fn locked<T>(action: impl AsyncFnOnce(Installation) -> laravel::Result<T>) -> laravel::Result<T> {
    db::connection("postgres")?
        .transaction(async |_| {
            let installation = Installation::query()
                .lock_for_update()
                .find_or_fail(Installation::ID)
                .await?;

            action(installation).await
        })
        .await
}

/// Compare without stopping at the first difference, whose position the response time would reveal.
fn same(expected: &str, given: &str) -> bool {
    expected.len() == given.len()
        && expected
            .bytes()
            .zip(given.bytes())
            .fold(0, |difference, (expected, given)| difference | (expected ^ given))
            == 0
}

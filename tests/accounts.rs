use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_database_refuses_an_email_with_capitals(_app: Application) -> laravel::Result<()> {
    let refused = tenancy::central(async {
        db::transaction(async |_| create!(User::factory() { email: "Ann@example.com" }).await).await
    })
    .await;

    assert!(refused.is_err_and(|error| error.to_string().contains("users_email_check")));

    Ok(())
}

#[laravel::test]
async fn the_database_refuses_a_second_installation(_app: Application) -> laravel::Result<()> {
    let refused = tenancy::central(async {
        db::transaction(async |_| db::query!("INSERT INTO installations (id) VALUES (2)").insert().await).await
    })
    .await;

    assert!(refused.is_err_and(|error| error.to_string().contains("installations_id_check")));

    Ok(())
}

fn with_other_sessions() -> Application {
    app::testing::configure_without_database()
        .with_envs([("SESSION_LIFETIME", "999"), ("SESSION_EXPIRE_ON_CLOSE", "false")])
        .create()
}

#[laravel::test(app = with_other_sessions)]
async fn sessions_end_with_the_browser_or_after_two_hours(app: Application) {
    let session = &app.config().session;

    assert!(session.expire_on_close);
    assert_eq!(session.lifetime.as_secs(), 2 * 60 * 60);
}

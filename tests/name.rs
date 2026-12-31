use laravel::testing::prelude::*;

fn renamed() -> Application {
    app::testing::configure_without_database()
        .with_envs([("APP_ENV", "local"), ("APP_NAME", "Other"), ("MAIL_FROM_NAME", "Other")])
        .create()
}

#[laravel::test(app = renamed)]
async fn the_environment_cannot_rename_omnia(app: Application) {
    app.get("/_dev/interface")
        .await
        .assert_see_html("Components · Omnia</title>");
    app.get("/_dev/mail")
        .await
        .assert_inertia()
        .satisfies("email.html", |html: String| {
            html.contains("Omnia. All rights reserved.") && !html.contains("Other")
        });

    assert_eq!(app.config().mail.from.name(), Some("Omnia"));
}

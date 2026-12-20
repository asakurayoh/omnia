use app::help::PAGES;
use app::models::{Locale, Setting, User};
use laravel::model::update;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) -> laravel::Result<()> {
    User::factory().admin().create().await?;

    app.get("/help").await.assert_redirect_to("/login");
    app.get("/help/sign-in").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn users_only_see_the_pages_for_everyone(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/help")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Help/Index")
        .has_count("sections", 1)
        .equals("sections.0.key", "using")
        .equals("sections.0.pages.0.slug", "sign-in")
        .equals("sections.0.pages.0.title", "Sign in");
    app.get("/help/sign-in")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Help/Show")
        .equals("section", "using")
        .equals("title", "Sign in");
    app.get("/help/install").acting_as(&user).await.assert_not_found();
    app.get("/help/item-types").acting_as(&user).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn administrators_see_every_section_in_order(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/help")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("sections", 4)
        .equals("sections.0.key", "start")
        .equals("sections.1.key", "using")
        .equals("sections.2.key", "administration")
        .equals("sections.3.key", "installation")
        .equals("sections.3.pages.0.slug", "install");
    app.get("/help/install")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("title", "Install Omnia on a server");

    Ok(())
}

#[laravel::test]
async fn pages_are_in_the_application_language(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut settings = Setting::current().await?;
    update!(settings { locale: Locale::Fr }).await?;

    app.get("/help")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("sections.0.pages.0.title", "Se connecter");
    app.get("/help/sign-in")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("title", "Se connecter");

    Ok(())
}

#[laravel::test]
async fn unknown_pages_are_not_found(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/help/nothing").acting_as(&admin).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn pages_only_require_existing_permissions(_app: Application) -> laravel::Result<()> {
    let every_permission = User::factory().admin().create().await?.permission_names().await?;

    for page in PAGES {
        if let Some(permission) = page.permission {
            assert!(
                every_permission.iter().any(|name| name == permission),
                "{} requires the unknown permission {permission}",
                page.slug
            );
        }
    }

    Ok(())
}

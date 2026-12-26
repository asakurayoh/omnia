use app::help::PAGES;
use app::models::{Locale, Setting, User, permissions};
use app::testing::{last_login_code, login_form};
use laravel::mail;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use spatie_permission::HasRoles;

#[laravel::test]
async fn guests_only_see_the_public_pages(app: Application) -> laravel::Result<()> {
    User::factory().admin().create().await?;

    app.get("/help")
        .await
        .assert_inertia()
        .component("Help/Index")
        .has_count("sections", 1)
        .equals("sections.0.key", "using")
        .has_count("sections.0.pages", 2)
        .equals("sections.0.pages.0.slug", "sign-in")
        .equals("sections.0.pages.1.slug", "how-sign-in-works");
    app.get("/help/sign-in")
        .await
        .assert_inertia()
        .component("Help/Show")
        .equals("section", "using")
        .equals("title", "Sign in");
    app.get("/help/nothing").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn guests_sign_in_to_read_the_other_pages(app: Application) -> laravel::Result<()> {
    User::factory().admin().create().await?;

    app.get("/help/concepts").await.assert_redirect_to("/login");
    app.get("/help/profile").await.assert_redirect_to("/login");
    app.get("/help/item-types").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn guests_land_back_on_the_page_once_signed_in(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory().admin() { email: "ada@example.com" }).await?;
    let mail = mail::fake();

    let visit = app.get("/help/install").await;
    visit.assert_redirect_to("/login");
    let code_sent = app
        .post("/login/code")
        .with_cookies_from(&visit)
        .form(&login_form(&app, "ada@example.com").await)
        .await;
    let code = last_login_code(&mail);

    app.post("/login")
        .with_cookies_from(&code_sent)
        .form([("code", code)])
        .await
        .assert_redirect_to("/help/install")
        .assert_authenticated_as(&admin);

    Ok(())
}

#[laravel::test]
async fn guests_read_the_help_in_the_application_language(app: Application) -> laravel::Result<()> {
    User::factory().admin().create().await?;
    let mut settings = Setting::current().await?;
    update!(settings { locale: Locale::Fr }).await?;

    app.get("/help/sign-in")
        .await
        .assert_inertia()
        .equals("title", "Se connecter")
        .equals("locale", "fr");

    Ok(())
}

#[laravel::test]
async fn the_help_waits_for_setup(app: Application) -> laravel::Result<()> {
    app.get("/help").await.assert_redirect_to("/setup");

    Ok(())
}

#[laravel::test]
async fn users_without_permissions_see_the_pages_for_every_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/help")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Help/Index")
        .has_count("sections", 1)
        .equals("sections.0.key", "using")
        .has_count("sections.0.pages", 9)
        .equals("sections.0.pages.0.slug", "concepts")
        .equals("sections.0.pages.1.slug", "sign-in")
        .equals("sections.0.pages.1.title", "Sign in")
        .equals("sections.0.pages.2.slug", "how-sign-in-works")
        .equals("sections.0.pages.3.slug", "profile")
        .equals("sections.0.pages.4.slug", "my-collection")
        .equals("sections.0.pages.5.slug", "statistics")
        .equals("sections.0.pages.6.slug", "entities")
        .equals("sections.0.pages.7.slug", "assistants")
        .equals("sections.0.pages.8.slug", "install-on-device");
    app.get("/help/concepts")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Help/Show")
        .equals("section", "using")
        .equals("title", "Item types, properties and items");
    app.get("/help/profile")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("title", "Change your profile or theme");
    app.get("/help/install").acting_as(&user).await.assert_not_found();
    app.get("/help/item-types").acting_as(&user).await.assert_not_found();
    app.get("/help/entity-types").acting_as(&user).await.assert_not_found();
    app.get("/help/property-kinds")
        .acting_as(&user)
        .await
        .assert_not_found();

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
        .equals("sections.2.pages.4.slug", "google")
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
async fn a_page_with_several_permissions_needs_one_of_them(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    user.give_permission_to(permissions::MANAGE_ENTITY_TYPES).await?;

    app.get("/help")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("sections", 2)
        .equals("sections.1.key", "administration")
        .has_count("sections.1.pages", 2)
        .equals("sections.1.pages.0.slug", "entity-types")
        .equals("sections.1.pages.1.slug", "property-kinds");
    app.get("/help/property-kinds").acting_as(&user).await.assert_ok();
    app.get("/help/item-types").acting_as(&user).await.assert_not_found();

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
        .equals("sections.0.pages.1.title", "Se connecter");
    app.get("/help/sign-in")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("title", "Se connecter");

    Ok(())
}

#[laravel::test]
async fn french_pages_keep_colons_with_their_words(app: Application) -> laravel::Result<()> {
    User::factory().admin().create().await?;
    let mut settings = Setting::current().await?;
    update!(settings { locale: Locale::Fr }).await?;

    app.get("/help/sign-in")
        .await
        .assert_inertia()
        .satisfies("html", |html: String| html.contains("\u{a0}:"));

    Ok(())
}

#[test]
fn french_code_keeps_its_ordinary_spaces() {
    for page in PAGES {
        let html = page.content(Locale::Fr).html;
        for code in html.split("<code").skip(1) {
            let (code, _) = code.split_once("</code>").expect("every <code> is closed");
            assert!(
                !code.contains('\u{a0}'),
                "{}: code got a non-breaking space: {code}",
                page.slug
            );
        }
    }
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
        for permission in page.permissions {
            assert!(
                every_permission.iter().any(|name| name == permission),
                "{} requires the unknown permission {permission}",
                page.slug
            );
        }
    }

    Ok(())
}

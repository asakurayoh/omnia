use app::models::User;
use app::support::locale::Locale;
use app::testing::install;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_profile_shows_the_name_and_the_email(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;

    app.get("/profile")
        .acting_as(&ann)
        .await
        .assert_ok()
        .assert_see_html("My profile · Omnia</title>")
        .assert_inertia()
        .component("Profile/Show")
        .equals("profile", json!({ "name": ann.name, "email": ann.email }))
        .equals("pending_email", json!(null));

    Ok(())
}

#[laravel::test]
async fn the_profile_is_at_the_address_of_the_main_language(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::Fr).await?;

    app.get("/profile").acting_as(&ann).await.assert_redirect_to("/profil");
    app.get("/profil")
        .acting_as(&ann)
        .await
        .assert_ok()
        .assert_see_html("Mon profil · Omnia</title>");
    app.put("/profil")
        .acting_as(&ann)
        .form([("name", "Ann Roy")])
        .await
        .assert_redirect_to("/profil");

    Ok(())
}

#[laravel::test]
async fn a_person_changes_their_name(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;

    app.put("/profile")
        .acting_as(&ann)
        .form([("name", " Ann Roy ")])
        .await
        .assert_redirect_to("/profile");
    assert_eq!(User::find_or_fail(ann.id).await?.name, "Ann Roy");

    for name in ["", "  ", &"a".repeat(256)] {
        app.put("/profile")
            .acting_as(&ann)
            .form([("name", name)])
            .await
            .assert_invalid(&["name"]);
    }

    Ok(())
}

#[laravel::test]
async fn a_guest_must_sign_in(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;

    app.get("/profile").await.assert_redirect_to("/login");
    app.put("/profile")
        .form([("name", "Sam")])
        .await
        .assert_redirect_to("/login");
    app.post("/profile/email")
        .form([("email", "sam@example.com")])
        .await
        .assert_redirect_to("/login");
    app.delete("/profile/email").await.assert_redirect_to("/login");
    app.delete("/profile/sessions").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn a_name_that_no_email_could_carry_is_refused(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;

    app.put("/profile")
        .acting_as(&ann)
        .form([("name", "Ann\nRoy")])
        .await
        .assert_invalid(&["name"]);

    Ok(())
}

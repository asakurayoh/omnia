use app::actions::memberships;
use app::models::{Role, Space, User};
use app::support::locale::Locale;
use app::testing::install;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

/// Someone who reads these spaces.
async fn member_of(spaces: &[&Space]) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    for space in spaces {
        memberships::add(&user, space, Role::Reader).await?;
    }

    Ok(user)
}

/// The names of the spaces that the page lists.
fn names(home: &TestResponse) -> Vec<String> {
    let page = home.assert_ok().assert_inertia();
    page.component("Home");
    let spaces = page.prop("spaces").and_then(Value::as_array).unwrap();

    spaces
        .iter()
        .map(|space| space["name"].as_str().unwrap().to_owned())
        .collect()
}

#[laravel::test]
async fn someone_with_a_single_space_enters_it_at_once(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let family = create!(Space::factory() { address: "famille", language: Locale::Fr }).await?;
    let club = create!(Space::factory() { name: "Club" }).await?;
    let sam = member_of(&[&family, &club]).await?;

    // Leaving a space leads to the other one, with the message...
    let left = app.post(format!("/{}/quitter", club.address)).acting_as(&sam).await;
    let home = app.get("/").acting_as(&sam).with_cookies_from(&left).await;
    home.assert_redirect_to("/famille");
    app.get("/famille")
        .acting_as(&sam)
        .with_cookies_from(&home)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Spaces/Show")
        .flash("toast", "You left “Club”.")
        .equals("user.hasSeveralSpaces", false);

    Ok(())
}

#[laravel::test]
async fn someone_with_several_spaces_chooses_among_theirs(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let zoo = create!(Space::factory() { name: "Zoo", address: "zoo" }).await?;
    let family = create!(Space::factory().closed() { name: "Élise", address: "elise" }).await?;
    let deleted = create!(Space::factory().being_deleted() { name: "Gone" }).await?;
    create!(Space::factory() { name: "Neighbours" }).await?;
    let sam = member_of(&[&zoo, &family, &deleted]).await?;

    app.get("/")
        .acting_as(&sam)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .equals(
            "spaces",
            json!([
                { "name": "Élise", "path": "/elise", "state": "closed" },
                { "name": "Zoo", "path": "/zoo", "state": "open" },
            ]),
        )
        .equals("user.hasSeveralSpaces", true);
    app.get("/elise")
        .acting_as(&sam)
        .await
        .assert_inertia()
        .component("Spaces/Closed");

    Ok(())
}

#[laravel::test]
async fn a_single_closed_space_is_listed(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let club = create!(Space::factory().closed() { name: "Club" }).await?;

    let home = app.get("/").acting_as(&member_of(&[&club]).await?).await;

    assert_eq!(names(&home), ["Club"]);

    Ok(())
}

#[laravel::test]
async fn a_superadmin_chooses_even_with_one_space_or_none(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let club = create!(Space::factory() { name: "Club" }).await?;
    create!(Space::factory() { name: "Neighbours" }).await?;

    assert!(names(&app.get("/").acting_as(&ann).await).is_empty());
    memberships::add(&ann, &club, Role::Reader).await?;
    assert_eq!(names(&app.get("/").acting_as(&ann).await), ["Club"]);

    Ok(())
}

#[laravel::test]
async fn someone_without_a_space_sees_an_empty_list(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    Space::factory().create().await?;

    let home = app.get("/").acting_as(&member_of(&[]).await?).await;

    assert!(names(&home).is_empty());

    Ok(())
}

#[laravel::test]
async fn the_home_page_tells_who_is_signed_in(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;

    app.get("/")
        .acting_as(&ann)
        .await
        .assert_ok()
        .assert_see_html(r#"<html lang="en">"#)
        .assert_see_html("Home page · Omnia</title>")
        .assert_inertia()
        .component("Home")
        .equals("locale", "en")
        .equals(
            "user",
            json!({ "name": ann.name, "superadmin": true, "hasSeveralSpaces": false }),
        );

    Ok(())
}

#[laravel::test]
async fn a_page_declares_the_language_of_the_main_site(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::Fr).await?;

    app.get("/")
        .acting_as(&ann)
        .await
        .assert_ok()
        .assert_see_html(r#"<html lang="fr">"#)
        .assert_see_html("Accueil · Omnia</title>")
        .assert_inertia()
        .equals("locale", "fr");

    Ok(())
}

#[laravel::test]
async fn a_guest_must_sign_in(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;

    app.get("/").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_browser_keeps_no_readable_copy_of_a_page(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;

    app.get("/")
        .acting_as(&ann)
        .await
        .assert_header("cache-control", "no-store")
        .assert_see_html(r#""encryptHistory":true"#);

    Ok(())
}

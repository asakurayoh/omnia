use app::actions::gravatar;
use app::actions::images::{self, ImageChange};
use app::models::{Image, ImageCrop, Picture, User};
use app::testing::{activities, image_files, last_activity};
use laravel::http::client::{self, Attachment};
use laravel::model::{create, update};
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// The hash of `ada@example.com`, as Gravatar wants it.
const ADA_HASH: &str = "b5fc85e55755f9e0d030a10ab4429b6b2944855f9a0d60077fe832becbc41d72";

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nthe rest of a picture";

async fn ada() -> laravel::Result<User> {
    create!(User::factory() { name: "Ada", email: "ada@example.com" }).await
}

/// Save the image of a user, `width` × `height` px, with its visible area.
async fn upload(app: &Application, user: &User, (width, height): (u32, u32), [x, y, size]: [i64; 3]) -> TestResponse {
    app.put("/profile/picture")
        .acting_as(user)
        .form([
            ("picture", "image".to_owned()),
            ("image_crop[x]", x.to_string()),
            ("image_crop[y]", y.to_string()),
            ("image_crop[size]", size.to_string()),
        ])
        .attach("image", Attachment::fake_image("me.png", width, height))
        .await
}

async fn save(app: &Application, user: &User, form: Value) -> TestResponse {
    app.put("/profile/picture").acting_as(user).json(form).await
}

async fn reloaded(user: &User) -> laravel::Result<User> {
    User::find_or_fail(user.id).await
}

fn image_of(user: &User) -> &Image {
    user.image.as_ref().expect("an image")
}

#[laravel::test]
async fn everyone_starts_with_the_icon_and_nothing_goes_to_gravatar(app: Application) -> laravel::Result<()> {
    let gravatar = client::fake();
    let user = ada().await?;

    assert_eq!(reloaded(&user).await?.picture, Picture::Icon);
    app.get("/profile")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("auth.user.picture", "icon")
        .equals("auth.user.image", Value::Null)
        .equals("auth.user.image_crop", Value::Null);
    app.get("/").acting_as(&user).await.assert_ok();

    // Nor for a user who chose their own image.
    let _disk = storage::fake("local")?;
    upload(&app, &user, (300, 300), [0, 0, 300])
        .await
        .assert_redirect_to("/profile");
    app.get("/profile").acting_as(&user).await.assert_ok();
    gravatar.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn the_server_passes_the_gravatar_on_and_only_gives_the_hash(app: Application) -> laravel::Result<()> {
    let gravatar = client::fake()
        .with("gravatar.com/avatar/*", client::response().body(PNG.to_vec()))
        .prevent_stray_requests();
    let user = ada().await?;

    save(&app, &user, json!({ "picture": "gravatar" }))
        .await
        .assert_redirect_to("/profile");
    assert_eq!(reloaded(&user).await?.picture, Picture::Gravatar);
    gravatar.assert_nothing_sent();

    app.get("/profile/gravatar")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_header("content-type", "image/png")
        .assert_header("cache-control", "private, max-age=86400");

    let sent = gravatar.sent();
    let [request] = sent.as_slice() else {
        panic!("{} requests were sent", sent.len());
    };
    assert_eq!(
        request.url(),
        format!("https://gravatar.com/avatar/{ADA_HASH}?s=256&d=404&r=g")
    );
    assert!(request.body().is_empty());
    for (name, value) in request.headers() {
        let value = value.to_str().unwrap_or_default().to_lowercase();
        assert!(!value.contains("ada") && !value.contains("omnia"), "{name}: {value}");
    }

    app.get("/profile/gravatar").await.assert_redirect_to("/login");
    gravatar.assert_sent_count(1);

    Ok(())
}

#[laravel::test]
async fn an_answer_that_is_no_picture_is_a_missing_one(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mut heavy = PNG.to_vec();
    heavy.resize(1024 * 1024 + 1, 0);
    let answer = client::response;

    for (what, answer) in [
        ("missing", answer().status(404)),
        ("an error", answer().status(503).body(PNG.to_vec())),
        (
            "a page",
            answer().header("content-type", "image/png").body("<html></html>"),
        ),
        ("an SVG", answer().body("<svg xmlns=\"http://www.w3.org/2000/svg\"/>")),
        ("a GIF", answer().body("GIF89a and the rest")),
        ("empty", answer()),
        ("too large", answer().body(heavy)),
        (
            "a redirect into the network",
            answer().status(302).header("location", "https://127.0.0.1/picture.png"),
        ),
    ] {
        let _gravatar = client::fake().with("gravatar.com/*", answer).prevent_stray_requests();
        let response = app.get("/profile/gravatar").acting_as(&user).await;
        assert_eq!(response.status(), 404, "{what}");
        response.assert_header("cache-control", "private, max-age=300");
    }

    let _unreachable = client::fake().with("gravatar.com/*", client::failed_connection());
    app.get("/profile/gravatar").acting_as(&user).await.assert_not_found();
    save(&app, &user, json!({ "picture": "gravatar" }))
        .await
        .assert_redirect_to("/profile");
    app.get("/profile").acting_as(&user).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_new_email_address_gets_its_own_gravatar(app: Application) -> laravel::Result<()> {
    let asked = client::fake().with("gravatar.com/*", client::response().body(PNG.to_vec()));
    let mut user = ada().await?;
    let before = gravatar::address(&user);
    app.get("/profile")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("auth.user.gravatar", before.as_str());

    update!(user {
        email: "grace@example.com"
    })
    .await?;

    let after = gravatar::address(&user);
    assert_ne!(after, before);
    app.get(&after).acting_as(&user).await.assert_ok();
    asked.assert_sent(|request| !request.url().contains(ADA_HASH));

    Ok(())
}

#[laravel::test]
async fn users_show_an_area_of_their_own_image(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = ada().await?;
    let other = create!(User::factory() { email: "grace@example.com" }).await?;

    upload(&app, &user, (600, 900), [50, 100, 400])
        .await
        .assert_redirect_to("/profile");

    let saved = reloaded(&user).await?;
    let id = image_of(&saved).id;
    assert_eq!(saved.picture, Picture::Image);
    app.get("/")
        .acting_as(&saved)
        .await
        .assert_inertia()
        .equals("auth.user.picture", "image")
        .equals("auth.user.image", json!({ "id": id, "width": 600, "height": 900 }))
        .equals("auth.user.image_crop", json!({ "x": 50, "y": 100, "size": 400 }));
    assert_eq!(reloaded(&other).await?.image, None);

    // The area changes later without the image, and stays when nothing is said of it.
    save(
        &app,
        &user,
        json!({ "picture": "image", "image_crop": { "x": 0, "y": 700, "size": 200 } }),
    )
    .await
    .assert_redirect_to("/profile");
    save(&app, &user, json!({ "picture": "image" }))
        .await
        .assert_redirect_to("/profile");
    let moved = reloaded(&user).await?;
    assert_eq!(image_of(&moved).id, id);
    assert_eq!(
        moved.image_crop,
        Some(ImageCrop {
            x: 0,
            y: 700,
            size: 200
        })
    );

    Ok(())
}

#[laravel::test]
async fn an_area_outside_the_image_or_too_small_is_refused(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = ada().await?;

    for area in [
        [201, 0, 400],
        [0, 501, 400],
        [0, 0, 601],
        [0, 0, 199],
        [0, 0, 0],
        [i64::from(u32::MAX), 0, 400],
    ] {
        upload(&app, &user, (600, 900), area)
            .await
            .assert_invalid_messages(&[("image_crop", "errors.invalid")]);
    }
    upload(&app, &user, (600, 900), [-1, 0, 400])
        .await
        .assert_invalid_messages(&[("image_crop.x", "errors.invalid")]);
    app.put("/profile/picture")
        .acting_as(&user)
        .form([("picture", "image")])
        .attach("image", Attachment::fake_image("me.png", 300, 300))
        .await
        .assert_invalid_messages(&[("image_crop", "errors.invalid")]);
    assert_eq!(reloaded(&user).await?.image, None);

    // Against the image already saved.
    upload(&app, &user, (600, 900), [200, 500, 400])
        .await
        .assert_redirect_to("/profile");
    save(
        &app,
        &user,
        json!({ "picture": "image", "image_crop": { "x": 201, "y": 500, "size": 400 } }),
    )
    .await
    .assert_invalid_messages(&[("image_crop", "errors.invalid")]);
    let kept = ImageCrop {
        x: 200,
        y: 500,
        size: 400,
    };
    assert_eq!(reloaded(&user).await?.image_crop, Some(kept));

    Ok(())
}

#[laravel::test]
async fn an_image_is_needed_to_show_it(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = ada().await?;

    save(&app, &user, json!({ "picture": "image" }))
        .await
        .assert_invalid_messages(&[("image", "errors.image_required")]);
    save(&app, &user, json!({ "picture": "initials" }))
        .await
        .assert_invalid_messages(&[("picture", "errors.invalid")]);
    app.put("/profile/picture")
        .acting_as(&user)
        .form([("picture", "image")])
        .attach("image", Attachment::from_data(b"GIF89a".to_vec(), "me.png"))
        .await
        .assert_invalid_messages(&[("image", "errors.image_type")]);

    upload(&app, &user, (300, 300), [0, 0, 300]).await.assert_redirect();
    save(&app, &user, json!({ "picture": "image", "remove_image": true }))
        .await
        .assert_invalid_messages(&[("image", "errors.image_required")]);
    let kept = reloaded(&user).await?;
    assert_eq!((kept.picture, kept.image.is_some()), (Picture::Image, true));
    assert_eq!(image_files().await?.len(), 4);

    Ok(())
}

#[laravel::test]
async fn the_image_stays_until_it_is_replaced_or_removed(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = ada().await?;
    upload(&app, &user, (600, 900), [50, 100, 400]).await.assert_redirect();
    let first = reloaded(&user).await?;

    for picture in ["icon", "gravatar"] {
        save(&app, &user, json!({ "picture": picture })).await.assert_redirect();
        let kept = reloaded(&user).await?;
        assert_eq!((&kept.image, kept.image_crop), (&first.image, first.image_crop));
        assert_eq!(image_files().await?.len(), 4);
    }

    upload(&app, &user, (300, 300), [0, 0, 300]).await.assert_redirect();
    let second = reloaded(&user).await?;
    assert_ne!(image_of(&second).id, image_of(&first).id);
    let left = image_files().await?;
    let folder = format!("images/{}/", image_of(&second).id);
    assert_eq!(left.len(), 4);
    assert!(left.iter().all(|file| file.starts_with(&folder)), "{left:?}");

    save(&app, &user, json!({ "picture": "icon", "remove_image": true }))
        .await
        .assert_redirect();
    let removed = reloaded(&user).await?;
    assert_eq!((removed.image, removed.image_crop), (None, None));
    assert!(image_files().await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn nobody_else_gets_the_image_of_a_user(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = ada().await?;
    let admin = create!(User::factory().admin() { email: "admin@example.com" }).await?;
    upload(&app, &user, (300, 300), [0, 0, 300]).await.assert_redirect();
    upload(&app, &admin, (300, 300), [0, 0, 300]).await.assert_redirect();
    let user = reloaded(&user).await?;
    let admin = reloaded(&admin).await?;
    let path = format!("/profile/images/{}", image_of(&user).id);

    app.get(format!("{path}/256"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_header("content-type", "image/webp")
        .assert_header("cache-control", "private, max-age=31536000, immutable");
    app.get(format!("{path}/256"))
        .acting_as(&admin)
        .await
        .assert_not_found();
    app.get(format!("{path}/256")).await.assert_redirect_to("/login");
    for missing in ["300", "original"] {
        app.get(format!("{path}/{missing}"))
            .acting_as(&user)
            .await
            .assert_not_found();
    }

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_sign_in(app: Application) -> laravel::Result<()> {
    ada().await?;

    app.put("/profile/picture")
        .form([("picture", "gravatar")])
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_choice_the_image_and_the_area_are_logged(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = ada().await?;
    let area = json!({ "x": 0, "y": 0, "size": 300 });

    upload(&app, &user, (300, 300), [0, 0, 300]).await.assert_redirect();
    let added = last_activity().await?;
    assert_eq!(added.log_name.as_deref(), Some("users"));
    assert_eq!(added.event.as_deref(), Some("updated"));
    assert_eq!(added.causer_id.as_deref(), Some(user.id.to_string().as_str()));
    assert_eq!(added.subject_id.as_deref(), Some(user.id.to_string().as_str()));
    assert_eq!(
        added.properties,
        json!({ "image": "added", "name": "Ada", "email": "ada@example.com" })
    );
    assert_eq!(
        added.attribute_changes,
        json!({
            "old": { "picture": "icon", "image_crop": null },
            "attributes": { "picture": "image", "image_crop": area },
        })
    );

    // Another image with the same area.
    upload(&app, &user, (300, 300), [0, 0, 300]).await.assert_redirect();
    let replaced = last_activity().await?;
    assert_ne!(replaced.id, added.id);
    assert_eq!(replaced.properties["image"], json!("replaced"));

    save(
        &app,
        &user,
        json!({ "picture": "image", "image_crop": { "x": 10, "y": 0, "size": 200 } }),
    )
    .await
    .assert_redirect();
    let moved = last_activity().await?;
    assert_eq!(moved.properties.get("image"), None);
    assert_eq!(
        moved.attribute_changes["attributes"],
        json!({ "image_crop": { "x": 10, "y": 0, "size": 200 } })
    );

    // Nothing changed: no entry.
    let entries = activities().await?.len();
    save(&app, &user, json!({ "picture": "image" })).await.assert_redirect();
    assert_eq!(activities().await?.len(), entries);

    Ok(())
}

#[laravel::test]
async fn the_images_regenerate_command_covers_the_images_of_users(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = ada().await?;
    upload(&app, &user, (300, 300), [0, 0, 300]).await.assert_redirect();
    let made = image_files().await?;
    let folder = format!("images/{}", image_of(&reloaded(&user).await?).id);
    storage::delete(&format!("{folder}/256.webp")).await?;

    app.command("images:regenerate")
        .await
        .assert_successful()
        .assert_error_output_contains("1 image regenerated.");
    assert_eq!(image_files().await?, made);

    storage::delete(&format!("{folder}/original.png")).await?;
    app.command("images:regenerate")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains(&format!("User {} (ada@example.com): its original is missing", user.id));

    Ok(())
}

#[laravel::test]
async fn an_area_fits_up_to_the_edges_of_the_image(_app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let contents = include_bytes!("fixtures/images/cover.avif").to_vec();
    let (image, _) = images::apply(ImageChange::Replace(contents), None).await?;
    let image = image.expect("an image of 800 × 1,200 px");
    let fits = |x, y, size| ImageCrop { x, y, size }.fits(&image);

    assert!(fits(0, 0, 800) && fits(0, 400, 800) && fits(533, 933, 267));
    assert!(!fits(1, 0, 800) && !fits(0, 401, 800) && !fits(0, 0, 266) && !fits(u32::MAX, 0, 800));

    Ok(())
}

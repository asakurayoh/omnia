use app::models::{Entity, EntityType, EntityTypeProperty, Gender, Header, Image, PropertyKind, User};
use app::testing::{activities, image_files, last_activity};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::str::Ulid;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// A type titled by its only property, Name, whose entities can have an image or not.
async fn entity_type(plural: &str, allows_image: bool) -> laravel::Result<(EntityType, EntityTypeProperty)> {
    let id = laravel::str::ulid();
    let header: Header = serde_json::from_value(json!({
        "subtitle_position": "below",
        "templates": [{ "title": [{ "property": id, "prefix": "", "suffix": "" }], "subtitle": [] }],
    }))?;
    let entity_type = create!(EntityType::factory() {
        singular: plural.trim_end_matches('s'),
        plural,
        slug: plural.to_lowercase(),
        header,
        allows_image,
    })
    .await?;
    let name = create!(entity_type.properties() {
        id,
        label: "Name",
        slug: "name",
        kind: PropertyKind::Text,
        required: true,
        position: 0,
    })
    .await?;

    Ok((entity_type, name))
}

fn portrait() -> Attachment {
    Attachment::fake_image("portrait.png", 300, 400)
}

/// Add an entity with an image, as the form does, which sends every field as text along with a file.
async fn post(
    app: &Application,
    user: &User,
    (entity_type, name): &(EntityType, EntityTypeProperty),
    title: &str,
    more: &[(&str, &str)],
) -> TestResponse {
    let mut fields = vec![
        ("entity_type_id", entity_type.id.to_string()),
        ("values", json!({ name.id.to_string(): title }).to_string()),
    ];
    fields.extend(more.iter().map(|(field, value)| (*field, (*value).to_owned())));

    app.post("/entities")
        .acting_as(user)
        .form(fields)
        .attach("image", portrait())
        .await
}

async fn add(
    app: &Application,
    user: &User,
    of: &(EntityType, EntityTypeProperty),
    title: &str,
) -> laravel::Result<Entity> {
    post(app, user, of, title, &[])
        .await
        .assert_redirect_to(format!("/entities/{}", of.0.slug));

    named(title).await
}

/// Add an entity with a copy of the image of the entity `source`, as the form of a copy does.
async fn copy_image(
    app: &Application,
    user: &User,
    (entity_type, name): &(EntityType, EntityTypeProperty),
    title: &str,
    source: Ulid,
    more: Value,
) -> TestResponse {
    let mut form = json!({
        "entity_type_id": entity_type.id,
        "values": { name.id.to_string(): title },
        "copy_image_from": source,
    });
    form.as_object_mut()
        .expect("an object")
        .extend(more.as_object().expect("an object").clone());

    app.post("/entities")
        .acting_as(user)
        .json(form)
        .header("Accept", "text/html")
        .await
}

async fn named(title: &str) -> laravel::Result<Entity> {
    Entity::query()
        .filter(Entity::title.eq(title))
        .order_by(Entity::id.desc())
        .first_or_fail()
        .await
}

fn image_of(entity: &Entity) -> &Image {
    entity.image.as_ref().expect("an image")
}

/// The type's definition, as its form sends it.
fn definition(entity_type: &EntityType, more: Value) -> Value {
    let mut form = json!({
        "singular": entity_type.singular,
        "plural": entity_type.plural,
        "gender": Gender::Masculine,
        "slug": entity_type.slug,
    });
    form.as_object_mut()
        .expect("an object")
        .extend(more.as_object().expect("an object").clone());

    form
}

#[laravel::test]
async fn a_type_allows_an_image_only_once_it_is_asked_to(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let form = |slug: &str| {
        json!({
            "singular": "Author", "plural": "Authors", "gender": "masculine", "slug": slug,
            "properties": [{ "label": "Name", "slug": "name", "kind": "text", "required": true }],
            "header": { "subtitle_position": "below", "templates": [{ "title": [{ "property": "name" }], "subtitle": [] }] },
        })
    };
    let mut allowing = form("poets");
    allowing["allows_image"] = json!(true);
    for form in [form("authors"), allowing] {
        app.post("/entity-types")
            .acting_as(&admin)
            .json(form)
            .await
            .assert_redirect_to("/entity-types");
    }
    app.get("/entity-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("entityTypes.0.allows_image", false)
        .equals("entityTypes.1.allows_image", true);

    let authors = EntityType::query()
        .filter(EntityType::slug.eq("authors"))
        .first_or_fail()
        .await?;
    // Left out, it stays as it is.
    for more in [json!({ "allows_image": true }), json!({})] {
        app.put(format!("/entity-types/{}", authors.id))
            .acting_as(&admin)
            .json(definition(&authors, more))
            .await
            .assert_redirect_to("/entity-types");
        assert!(EntityType::find_or_fail(authors.id).await?.allows_image);
    }
    assert_eq!(
        last_activity().await?.attribute_changes,
        json!({ "old": { "allows_image": false }, "attributes": { "allows_image": true } })
    );

    Ok(())
}

#[laravel::test]
async fn any_user_adds_replaces_and_removes_the_image_of_an_entity(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let authors = entity_type("Authors", true).await?;

    let frank = add(&app, &user, &authors, "Frank Herbert").await?;
    let first = image_of(&frank).id;
    let added = last_activity().await?;
    assert_eq!(added.event.as_deref(), Some("created"));
    assert_eq!(added.properties["image"], json!("added"));
    assert_eq!(added.properties["singular"], json!("Author"));
    assert_eq!(image_files().await?.len(), 5);
    app.get("/entities/authors")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("entityType.allows_image", true)
        .equals(
            "entities.data.0.image",
            json!({ "id": first, "width": 300, "height": 400 }),
        );

    let other = User::factory().create().await?;
    let path = format!("/entities/{}", frank.id);
    let values = json!({ authors.1.id.to_string(): "Frank Herbert" });
    app.put(&path)
        .acting_as(&other)
        .form([("values", values.to_string())])
        .attach("image", portrait())
        .await
        .assert_redirect_to("/");
    let second = image_of(&Entity::find_or_fail(frank.id).await?).id;
    assert_ne!(second, first);
    let replaced = last_activity().await?;
    assert_eq!(replaced.properties["image"], json!("replaced"));
    let left = image_files().await?;
    assert_eq!(left.len(), 5);
    assert!(
        left.iter().all(|file| file.starts_with(&format!("images/{second}/"))),
        "only the new image's files are left: {left:?}"
    );

    // Neither a file nor `remove_image`: it stays, and nothing changed, so there is no entry.
    app.put(&path)
        .acting_as(&other)
        .json(json!({ "values": values }))
        .await
        .assert_redirect_to("/");
    assert_eq!(image_of(&Entity::find_or_fail(frank.id).await?).id, second);
    assert_eq!(last_activity().await?.id, replaced.id);

    app.put(&path)
        .acting_as(&other)
        .json(json!({ "values": values, "remove_image": true }))
        .await
        .assert_redirect_to("/");
    assert_eq!(Entity::find_or_fail(frank.id).await?.image, None);
    assert_eq!(last_activity().await?.properties["image"], json!("removed"));
    assert!(image_files().await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn the_form_of_an_item_gets_the_entity_it_adds_with_its_image(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let (authors, name) = entity_type("Authors", true).await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("entityTypes.0.allows_image", true);
    let response = app
        .post("/entities")
        .acting_as(&user)
        .form([
            ("entity_type_id", authors.id.to_string()),
            ("values", json!({ name.id.to_string(): "Frank Herbert" }).to_string()),
        ])
        .attach("image", portrait())
        .header("Accept", "application/json")
        .await;
    response.assert_ok();

    let added: Value = response.json();
    assert_eq!(added["image"]["id"], json!(image_of(&named("Frank Herbert").await?).id));

    Ok(())
}

#[laravel::test]
async fn an_image_is_refused_for_a_type_that_does_not_allow_it(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let publishers = entity_type("Publishers", false).await?;

    post(&app, &user, &publishers, "Chilton Books", &[])
        .await
        .assert_invalid_messages(&[("image", "errors.invalid")]);
    assert_eq!(Entity::query().count().await?, 0);

    let values = json!({ publishers.1.id.to_string(): "Chilton Books" });
    app.post("/entities")
        .acting_as(&user)
        .json(json!({ "entity_type_id": publishers.0.id, "values": values }))
        .header("Accept", "text/html")
        .await
        .assert_redirect_to("/entities/publishers");
    let chilton = named("Chilton Books").await?;
    app.put(format!("/entities/{}", chilton.id))
        .acting_as(&user)
        .form([("values", values.to_string())])
        .attach("image", portrait())
        .await
        .assert_invalid_messages(&[("image", "errors.invalid")]);
    assert_eq!(Entity::find_or_fail(chilton.id).await?.image, None);
    assert!(image_files().await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_duplicate_leaves_no_file_until_it_is_accepted_with_its_image(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let authors = entity_type("Authors", true).await?;
    let first = add(&app, &user, &authors, "Frank Herbert").await?;

    post(&app, &user, &authors, "frank herbert", &[])
        .await
        .assert_invalid_messages(&[("duplicate", "Frank Herbert")]);
    assert_eq!(image_files().await?.len(), 5);

    // In a form with a file, Inertia sends `true` as `1`.
    post(&app, &user, &authors, "frank herbert", &[("accept_duplicate", "1")])
        .await
        .assert_redirect_to("/entities/authors");
    let second = named("frank herbert").await?;
    assert_ne!(image_of(&second).id, image_of(&first).id);
    assert_eq!(image_files().await?.len(), 10);

    let ursula = add(&app, &user, &authors, "Ursula K. Le Guin").await?;
    let before = image_files().await?;
    let rename = async |accept: Option<&str>| {
        let mut fields = vec![(
            "values",
            json!({ authors.1.id.to_string(): "FRANK HERBERT" }).to_string(),
        )];
        fields.extend(accept.map(|accept| ("accept_duplicate", accept.to_owned())));

        app.put(format!("/entities/{}", ursula.id))
            .acting_as(&user)
            .form(fields)
            .attach("image", portrait())
            .await
    };
    rename(None).await.assert_invalid(&["duplicate"]);
    assert_eq!(image_files().await?, before);
    rename(Some("1")).await.assert_redirect_to("/");
    let renamed = Entity::find_or_fail(ursula.id).await?;
    assert_eq!(renamed.title.as_deref(), Some("FRANK HERBERT"));
    assert_ne!(image_of(&renamed).id, image_of(&ursula).id);
    assert_eq!(image_files().await?.len(), before.len());

    Ok(())
}

#[laravel::test]
async fn no_longer_allowing_an_image_deletes_them_once_confirmed(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let admin = User::factory().admin().create().await?;
    let authors = entity_type("Authors", true).await?;
    let publishers = entity_type("Publishers", true).await?;
    let frank = add(&app, &admin, &authors, "Frank Herbert").await?;
    add(&app, &admin, &authors, "Isaac Asimov").await?;
    let chilton = add(&app, &admin, &publishers, "Chilton Books").await?;
    let path = format!("/entity-types/{}", authors.0.id);

    app.get("/entity-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals(
            "imageCounts",
            json!({ authors.0.id.to_string(): 2, publishers.0.id.to_string(): 1 }),
        );

    // Nothing is saved, and the answer has the number to ask about, whatever the page knew.
    let entries = activities().await?.len();
    let mut off = definition(&authors.0, json!({ "allows_image": false }));
    off["plural"] = json!("Writers");
    app.put(&path)
        .acting_as(&admin)
        .json(&off)
        .await
        .assert_invalid_messages(&[("images", "2")]);
    let unchanged = EntityType::find_or_fail(authors.0.id).await?;
    assert!(unchanged.allows_image);
    assert_eq!(unchanged.plural, "Authors");
    assert_eq!(image_files().await?.len(), 15);
    assert_eq!(activities().await?.len(), entries);

    // An entity got an image after one deletion was accepted.
    off["delete_images"] = json!(1);
    app.put(&path)
        .acting_as(&admin)
        .json(&off)
        .await
        .assert_invalid_messages(&[("images", "2")]);
    assert!(EntityType::find_or_fail(authors.0.id).await?.allows_image);
    assert_eq!(image_files().await?.len(), 15);
    assert_eq!(activities().await?.len(), entries);

    off["delete_images"] = json!(2);
    app.put(&path)
        .acting_as(&admin)
        .json(&off)
        .await
        .assert_redirect_to("/entity-types");
    assert!(!EntityType::find_or_fail(authors.0.id).await?.allows_image);
    assert_eq!(Entity::find_or_fail(frank.id).await?.image, None);
    let left = image_files().await?;
    assert_eq!(left.len(), 5);
    assert!(
        left.iter()
            .all(|file| file.starts_with(&format!("images/{}/", image_of(&chilton).id))),
        "only the publisher's files are left: {left:?}"
    );

    assert_eq!(activities().await?.len(), entries + 1);
    let entry = last_activity().await?;
    assert_eq!(entry.subject_type.as_deref(), Some("entity_type"));
    assert_eq!(entry.event.as_deref(), Some("updated"));
    assert_eq!(entry.properties["images"], json!(2));
    assert_eq!(
        entry.attribute_changes,
        json!({
            "old": { "plural": "Authors", "allows_image": true },
            "attributes": { "plural": "Writers", "allows_image": false },
        })
    );

    Ok(())
}

#[laravel::test]
async fn fewer_images_than_accepted_are_deleted_without_asking_again(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let admin = User::factory().admin().create().await?;
    let authors = entity_type("Authors", true).await?;
    add(&app, &admin, &authors, "Frank Herbert").await?;
    let mut off = definition(&authors.0, json!({ "allows_image": false }));
    off["delete_images"] = json!(3);

    app.put(format!("/entity-types/{}", authors.0.id))
        .acting_as(&admin)
        .json(off)
        .await
        .assert_redirect_to("/entity-types");

    assert!(image_files().await?.is_empty());
    assert_eq!(
        last_activity().await?.properties["images"],
        1,
        "the number really deleted"
    );

    Ok(())
}

#[laravel::test]
async fn no_longer_allowing_an_image_that_no_entity_has_asks_nothing(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (authors, name) = entity_type("Authors", true).await?;
    app.post("/entities")
        .acting_as(&admin)
        .json(json!({ "entity_type_id": authors.id, "values": { name.id.to_string(): "Frank Herbert" } }))
        .header("Accept", "text/html")
        .await
        .assert_redirect_to("/entities/authors");

    app.put(format!("/entity-types/{}", authors.id))
        .acting_as(&admin)
        .json(definition(&authors, json!({ "allows_image": false })))
        .await
        .assert_redirect_to("/entity-types");

    assert!(!EntityType::find_or_fail(authors.id).await?.allows_image);
    assert_eq!(last_activity().await?.properties.get("images"), None);

    Ok(())
}

#[laravel::test]
async fn only_signed_in_users_get_the_reduced_images_of_an_entity(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let authors = entity_type("Authors", true).await?;
    let frank = add(&app, &user, &authors, "Frank Herbert").await?;
    let path = format!("/entities/{}/images/{}", frank.id, image_of(&frank).id);

    for reader in [&user, &other] {
        app.get(format!("{path}/256"))
            .acting_as(reader)
            .await
            .assert_ok()
            .assert_header("content-type", "image/webp")
            .assert_header("cache-control", "private, max-age=31536000, immutable");
    }
    app.get(format!("{path}/256")).await.assert_redirect_to("/login");
    for missing in [
        format!("{path}/300"),
        format!("{path}/original"),
        format!("/entities/{}/images/{}/256", frank.id, frank.id),
    ] {
        app.get(missing).acting_as(&user).await.assert_not_found();
    }

    Ok(())
}

#[laravel::test]
async fn deleting_an_entity_or_its_type_deletes_the_files(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let admin = User::factory().admin().create().await?;
    let authors = entity_type("Authors", true).await?;
    let frank = add(&app, &admin, &authors, "Frank Herbert").await?;
    add(&app, &admin, &authors, "Isaac Asimov").await?;
    assert_eq!(image_files().await?.len(), 10);

    app.delete(format!("/entities/{}", frank.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/entities/authors");
    assert_eq!(image_files().await?.len(), 5);
    assert_eq!(last_activity().await?.properties.get("image"), None);

    app.delete(format!("/entity-types/{}", authors.0.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/entity-types");
    assert_eq!(Entity::query().count().await?, 0);
    assert!(image_files().await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn the_images_regenerate_command_covers_entities(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let authors = entity_type("Authors", true).await?;
    let frank = add(&app, &user, &authors, "Frank Herbert").await?;
    let made = image_files().await?;
    for width in app::actions::images::WIDTHS {
        storage::delete(&format!("images/{}/{width}.webp", image_of(&frank).id)).await?;
    }

    app.command("images:regenerate")
        .await
        .assert_successful()
        .assert_error_output_contains("1 image regenerated.");
    assert_eq!(image_files().await?, made);

    let original = format!("images/{}/original.png", image_of(&frank).id);
    storage::delete(&original).await?;
    app.command("images:regenerate")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains(&format!(
            "Entity {} (Author): its original is missing, {original}",
            frank.id
        ))
        .assert_error_output_contains("0 images regenerated, 1 failed.");

    Ok(())
}

#[laravel::test]
async fn the_page_learns_the_image_of_the_entity_just_added(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let (authors, name) = entity_type("Authors", true).await?;

    app.post("/entities")
        .acting_as(&user)
        .form([
            ("entity_type_id", authors.id.to_string()),
            ("values", json!({ name.id.to_string(): "Frank Herbert" }).to_string()),
        ])
        .attach("image", portrait())
        .follow_redirects()
        .await
        .assert_inertia()
        .has_flash("added.image.id")
        .flash("added.image.height", 400);

    Ok(())
}

#[laravel::test]
async fn a_copy_asks_about_its_title_then_gets_its_own_image(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let authors = entity_type("Authors", true).await?;
    let frank = add(&app, &user, &authors, "Frank Herbert").await?;
    let before = image_files().await?;
    // Any user copies it.
    let other = User::factory().create().await?;
    let copy = async |more: Value| copy_image(&app, &other, &authors, "Frank Herbert", frank.id, more).await;

    copy(json!({}))
        .await
        .assert_invalid_messages(&[("duplicate", "Frank Herbert")]);
    assert_eq!(image_files().await?, before);

    copy(json!({ "accept_duplicate": true }))
        .await
        .assert_redirect_to("/entities/authors");
    let copied = named("Frank Herbert").await?;
    assert_ne!(copied.id, frank.id);
    assert_ne!(image_of(&copied).id, image_of(&frank).id);
    assert_eq!(last_activity().await?.properties["image"], json!("added"));
    assert_eq!(image_files().await?.len(), 10);

    let admin = User::factory().admin().create().await?;
    app.delete(format!("/entities/{}", frank.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/entities/authors");
    let left = image_files().await?;
    assert_eq!(left.len(), 5);
    assert!(
        left.iter()
            .all(|file| file.starts_with(&format!("images/{}/", image_of(&copied).id))),
        "only the copy's files are left: {left:?}"
    );

    Ok(())
}

#[laravel::test]
async fn an_image_to_copy_that_is_gone_or_of_another_type_is_refused_unless_the_type_allows_none(
    app: Application,
) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let authors = entity_type("Authors", true).await?;
    let publishers = entity_type("Publishers", false).await?;
    let frank = add(&app, &user, &authors, "Frank Herbert").await?;
    let without = create!(Entity::factory() { entity_type_id: authors.0.id }).await?;

    let countries = entity_type("Countries", true).await?;
    let france = add(&app, &user, &countries, "France").await?;

    for source in [without.id, france.id, laravel::str::ulid()] {
        copy_image(&app, &user, &authors, "Ursula K. Le Guin", source, json!({}))
            .await
            .assert_invalid_messages(&[("image", "errors.image_to_copy")]);
    }

    copy_image(&app, &user, &publishers, "Chilton Books", frank.id, json!({}))
        .await
        .assert_redirect_to("/entities/publishers");
    assert_eq!(named("Chilton Books").await?.image, None);
    assert_eq!(image_files().await?.len(), 10);

    Ok(())
}

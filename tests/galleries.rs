use std::collections::HashMap;
use std::io::Cursor;

use app::actions::images::ImageChange;
use app::actions::{entities, entity_types, galleries, item_types, items};
use app::models::{
    Entity, EntityType, EntityTypeProperty, Item, ItemType, ItemTypeProperty, PropertyKind, PropertyRules, SentImage,
    SentValues, SharedProperty, User, gallery_images,
};
use app::testing::{activities, image_files, last_activity};
use image::{ImageFormat, RgbImage};
use laravel::db;
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::storage;
use laravel::str::{self, Ulid};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// The files of one image: its original and three reduced ones.
const FILES: usize = 4;

fn picture(format: ImageFormat) -> Vec<u8> {
    let mut contents = Cursor::new(Vec::new());
    RgbImage::new(60, 40)
        .write_to(&mut contents, format)
        .expect("an encoded picture");

    contents.into_inner()
}

fn at_most(images: u32) -> PropertyRules {
    PropertyRules {
        max_images: Some(images),
        ..PropertyRules::default()
    }
}

async fn property(item_type: &ItemType, slug: &str, position: i32) -> laravel::Result<ItemTypeProperty> {
    create!(item_type.properties() {
        label: slug,
        slug,
        kind: PropertyKind::Gallery,
        required: false,
        rules: Some(at_most(10)),
        position,
    })
    .await
}

/// Books with two galleries, Photos and Damage.
async fn books() -> laravel::Result<(ItemType, ItemTypeProperty, ItemTypeProperty)> {
    let books = create!(ItemType::factory() { singular: "Book", plural: "Books", slug: "books" }).await?;
    let (photos, damage) = (
        property(&books, "photos", 0).await?,
        property(&books, "damage", 1).await?,
    );

    Ok((books, photos, damage))
}

/// Authors with a gallery, Photos.
async fn authors() -> laravel::Result<(EntityType, EntityTypeProperty)> {
    let authors = create!(EntityType::factory() { singular: "Author", plural: "Authors", slug: "authors" }).await?;
    let photos = create!(authors.properties() {
        label: "Photos",
        slug: "photos",
        kind: PropertyKind::Gallery,
        required: false,
        rules: Some(at_most(10)),
        position: 0,
    })
    .await?;

    Ok((authors, photos))
}

/// Send an image as the form does, and return its id.
async fn send(app: &Application, user: &User) -> Ulid {
    let sent = app
        .post("/sent-images")
        .acting_as(user)
        .attach("image", Attachment::from_data(picture(ImageFormat::Png), "photo.png"))
        .await;
    sent.assert_ok();

    sent.json()["id"].as_str().expect("an id").parse().expect("a ULID")
}

async fn send_several<const N: usize>(app: &Application, user: &User) -> [Ulid; N] {
    let mut ids = Vec::new();
    for _ in 0..N {
        ids.push(send(app, user).await);
    }

    ids.try_into().expect("as many")
}

async fn add(app: &Application, user: &User, item_type: &ItemType, values: Value) -> TestResponse {
    app.post("/items")
        .acting_as(user)
        .json(json!({ "item_type_id": item_type.id, "values": values }))
        .await
}

/// A new item with these images in the gallery.
async fn item_with(app: &Application, user: &User, photos: &ItemTypeProperty, ids: &[Ulid]) -> laravel::Result<Item> {
    let item_type = ItemType::find_or_fail(photos.item_type_id).await?;
    add(app, user, &item_type, json!({ photos.id.to_string(): ids }))
        .await
        .assert_redirect();

    Item::query().order_by(Item::id.desc()).first_or_fail().await
}

async fn entity_with(user: &User, photos: &EntityTypeProperty, count: usize) -> laravel::Result<Entity> {
    let mut ids = Vec::new();
    for _ in 0..count {
        ids.push(galleries::send(user, picture(ImageFormat::Png)).await?.id);
    }
    let values: HashMap<String, Value> = HashMap::from([(photos.id.to_string(), json!(ids))]);
    let values = SentValues::from(values).by(user);

    entities::create(photos.entity_type_id, values, ImageChange::Keep, None, true).await
}

async fn save(app: &Application, user: &User, item: &Item, values: Value) -> TestResponse {
    app.put(format!("/items/{}", item.id))
        .acting_as(user)
        .json(json!({ "values": values }))
        .await
}

fn ids_of(item: &Item) -> Vec<Ulid> {
    gallery_images(&item.values).map(|image| image.id).collect()
}

async fn image_count() -> laravel::Result<usize> {
    Ok(image_files().await?.len() / FILES)
}

/// The properties of a type as its form sends them, without those of `removed`.
fn fields_without(properties: &[ItemTypeProperty], removed: Ulid) -> Vec<Value> {
    properties
        .iter()
        .filter(|property| property.id != removed)
        .map(|property| {
            json!({
                "id": property.id, "label": property.label, "slug": property.slug, "kind": property.kind,
                "required": property.required, "rules": property.rules,
            })
        })
        .collect()
}

#[laravel::test]
async fn an_image_is_checked_when_it_is_sent_and_waits_for_its_form(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let mut heavy = picture(ImageFormat::Jpeg);
    heavy.resize(10 * 1024 * 1024 + 1, 0);
    let mut cut = picture(ImageFormat::Png);
    cut.truncate(cut.len() / 2);

    for (contents, message) in [
        (b"GIF89a".to_vec(), "errors.image_type"),
        (heavy, "errors.image_size"),
        (cut, "errors.image_unreadable"),
    ] {
        app.post("/sent-images")
            .acting_as(&user)
            .attach("image", Attachment::from_data(contents, "photo.jpg"))
            .await
            .assert_invalid_messages(&[("image", message)]);
    }
    app.post("/sent-images")
        .acting_as(&user)
        .await
        .assert_invalid(&["image"]);
    app.post("/sent-images")
        .attach("image", Attachment::fake_image("photo.png", 10, 10))
        .await
        .assert_redirect_to("/login");
    assert_eq!(image_count().await?, 0);

    let sent = app
        .post("/sent-images")
        .acting_as(&user)
        .attach("image", Attachment::fake_image("photo.png", 30, 40))
        .await;

    let waiting = SentImage::query().first_or_fail().await?;
    assert_eq!(sent.json(), json!({ "id": waiting.id, "width": 30, "height": 40 }));
    assert_eq!(waiting.user_id, Some(user.id));
    assert_eq!(image_files().await?.len(), FILES);

    Ok(())
}

#[laravel::test]
async fn an_item_keeps_the_images_of_its_galleries_in_their_order(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let (books, photos, damage) = books().await?;
    let [first, second, third] = send_several(&app, &user).await;

    add(
        &app,
        &user,
        &books,
        json!({ photos.id.to_string(): [second, first], damage.id.to_string(): [third] }),
    )
    .await
    .assert_redirect_to("/");

    let item = Item::query().first_or_fail().await?;
    let stored = serde_json::to_value(&*item.values)?;
    assert_eq!(
        stored[photos.id.to_string()][0],
        json!({ "id": second, "extension": "png", "width": 60, "height": 40 })
    );
    assert_eq!(SentImage::query().count().await?, 0);
    let page = app.get(format!("/items/{}", item.id)).acting_as(&user).await;
    page.assert_inertia().equals(
        &format!("item.values.{}", photos.id),
        json!([{ "id": second, "width": 60, "height": 40 }, { "id": first, "width": 60, "height": 40 }]),
    );

    // The entry counts them, and nothing shows them.
    let entry = last_activity().await?;
    assert_eq!(
        entry.properties["galleries"],
        json!({ photos.id.to_string(): { "added": 2, "removed": 0 }, damage.id.to_string(): { "added": 1, "removed": 0 } })
    );
    assert!(!serde_json::to_string(&entry)?.contains(&first.to_string()));
    let history = app.get(format!("/items/{}/history", item.id)).acting_as(&user).await;
    assert_eq!(
        history.json()["entries"][0]["properties"]["galleries"][photos.id.to_string()]["added"],
        json!(2)
    );

    Ok(())
}

#[laravel::test]
async fn an_edit_adds_removes_and_reorders_the_images(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let (_, photos, _) = books().await?;
    let [first, second, third] = send_several(&app, &user).await;
    let item = item_with(&app, &user, &photos, &[first, second]).await?;
    let entries = activities().await?.len();

    // A new order alone has no entry.
    save(&app, &user, &item, json!({ photos.id.to_string(): [second, first] }))
        .await
        .assert_redirect();
    assert_eq!(ids_of(&Item::find_or_fail(item.id).await?), [second, first]);
    assert_eq!(activities().await?.len(), entries);

    save(&app, &user, &item, json!({ photos.id.to_string(): [third, first] }))
        .await
        .assert_redirect();
    assert_eq!(ids_of(&Item::find_or_fail(item.id).await?), [third, first]);
    let entry = last_activity().await?;
    assert_eq!(entry.event.as_deref(), Some("updated"));
    assert_eq!(
        entry.properties["galleries"],
        json!({ photos.id.to_string(): { "added": 1, "removed": 1 } })
    );
    let files = image_files().await?;
    assert_eq!(files.len(), 2 * FILES);
    assert!(!files.iter().any(|file| file.contains(&second.to_string())));

    // Without the gallery, none is left.
    save(&app, &user, &item, json!({})).await.assert_redirect();
    assert_eq!(image_count().await?, 0);
    assert_eq!(
        last_activity().await?.properties["galleries"][photos.id.to_string()],
        json!({ "added": 0, "removed": 2 })
    );

    Ok(())
}

#[laravel::test]
async fn nobody_takes_nor_reads_the_image_that_someone_else_sent(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let (books, photos, _) = books().await?;
    let (_, portraits) = authors().await?;
    let sent = send(&app, &owner).await;

    // Even an administrator.
    let other = User::factory().admin().create().await?;
    let mine = item_with(&app, &other, &photos, &[]).await?;
    let author = entity_with(&other, &portraits, 0).await?;
    let mut answers = Vec::new();
    for id in [sent, str::ulid()] {
        let added = add(&app, &other, &books, json!({ photos.id.to_string(): [id] })).await;
        added.assert_invalid_messages(&[(&format!("values.{}.0", photos.id), "errors.image_gone")]);
        answers.push((added.status(), added.text()));
        save(&app, &other, &mine, json!({ photos.id.to_string(): [id] }))
            .await
            .assert_invalid(&[&format!("values.{}.0", photos.id)]);
        app.put(format!("/entities/{}", author.id))
            .acting_as(&other)
            .json(json!({ "values": { portraits.id.to_string(): [id] } }))
            .await
            .assert_invalid(&[&format!("values.{}.0", portraits.id)]);
    }
    assert_eq!(answers[0], answers[1], "the answer tells nothing");

    // No address gives it, not even to its sender, until it's saved.
    for user in [&owner, &other] {
        for path in [
            format!("/entities/{}/images/{sent}/128", author.id),
            format!("/sent-images/{sent}/128"),
        ] {
            app.get(path).acting_as(user).await.assert_not_found();
        }
    }
    app.get(format!("/items/{}/images/{sent}/128", mine.id))
        .acting_as(&other)
        .await
        .assert_not_found();
    assert_eq!(SentImage::find_or_fail(sent).await?.user_id, Some(owner.id));
    assert_eq!(image_count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn only_its_owner_gets_an_image_of_an_items_gallery(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let other = User::factory().admin().create().await?;
    let (_, photos, _) = books().await?;
    let (_, portraits) = authors().await?;
    let sent = send(&app, &owner).await;
    let item = item_with(&app, &owner, &photos, &[sent]).await?;
    let path = format!("/items/{}/images/{sent}/256", item.id);

    app.get(&path)
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_header("content-type", "image/webp");
    app.get(&path).acting_as(&other).await.assert_forbidden();
    app.get(&path).await.assert_redirect_to("/login");

    // Through an item of their own, it isn't there.
    let mine = item_with(&app, &other, &photos, &[]).await?;
    app.get(format!("/items/{}/images/{sent}/256", mine.id))
        .acting_as(&other)
        .await
        .assert_not_found();

    // Once removed, no longer.
    save(&app, &owner, &item, json!({})).await.assert_redirect();
    app.get(&path).acting_as(&owner).await.assert_not_found();

    // Every signed-in user sees an entity.
    let author = entity_with(&owner, &portraits, 1).await?;
    let portrait = author.images().next().expect("an image").id;
    app.get(format!("/entities/{}/images/{portrait}/256", author.id))
        .acting_as(&other)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_gallery_refuses_the_images_of_another_one(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let (books, photos, damage) = books().await?;
    let [saved, waiting] = send_several(&app, &user).await;
    let item = item_with(&app, &user, &photos, &[saved]).await?;
    let (photos, damage) = (photos.id.to_string(), damage.id.to_string());

    for (values, field) in [
        // Another item's, and another gallery's of the same one.
        (json!({ photos.as_str(): [saved] }), format!("values.{photos}.0")),
        (
            json!({ photos.as_str(): [waiting], damage.as_str(): [waiting] }),
            format!("values.{damage}.0"),
        ),
    ] {
        add(&app, &user, &books, values)
            .await
            .assert_invalid_messages(&[(&field, "errors.image_gone")]);
    }
    save(&app, &user, &item, json!({ damage.as_str(): [saved] }))
        .await
        .assert_invalid_messages(&[(&format!("values.{damage}.0"), "errors.image_gone")]);
    for (value, field) in [
        (json!([waiting, waiting]), format!("values.{photos}.1")),
        (json!("photo"), format!("values.{photos}")),
        (
            json!([{ "id": waiting, "extension": "png", "width": 1, "height": 1 }]),
            format!("values.{photos}.0"),
        ),
    ] {
        add(&app, &user, &books, json!({ photos.as_str(): value }))
            .await
            .assert_invalid_messages(&[(&field, "errors.invalid")]);
    }

    // The refusals lost nothing: the form can be sent again.
    assert_eq!(image_count().await?, 2);
    add(&app, &user, &books, json!({ damage.as_str(): [waiting] }))
        .await
        .assert_redirect();
    assert_eq!(image_count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn a_lowered_maximum_deletes_nothing_and_takes_no_other_image(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let (books, mut photos, _) = books().await?;
    let [first, second, third, fourth] = send_several(&app, &user).await;
    let field = photos.id.to_string();
    let item = item_with(&app, &user, &photos, &[first, second, third]).await?;
    update!(photos {
        rules: Some(at_most(2))
    })
    .await?;

    save(&app, &user, &item, json!({ field.as_str(): [third, first, second] }))
        .await
        .assert_redirect();
    for ids in [vec![first, second, third, fourth], vec![first, second, fourth]] {
        save(&app, &user, &item, json!({ field.as_str(): ids }))
            .await
            .assert_invalid_messages(&[(&format!("values.{field}"), "errors.gallery_full_other?count=2")]);
    }
    assert_eq!(ids_of(&Item::find_or_fail(item.id).await?), [third, first, second]);

    // A copy keeps what the original has.
    app.post("/items")
        .acting_as(&user)
        .json(json!({
            "item_type_id": books.id, "values": { field.as_str(): [third, first, second] }, "copy_galleries_from": item.id,
        }))
        .await
        .assert_redirect();

    save(&app, &user, &item, json!({ field.as_str(): [first, fourth] }))
        .await
        .assert_redirect();
    assert_eq!(ids_of(&Item::find_or_fail(item.id).await?), [first, fourth]);

    Ok(())
}

#[laravel::test]
async fn a_required_gallery_needs_an_image(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let (books, mut photos, _) = books().await?;
    update!(photos { required: true }).await?;
    let field = photos.id.to_string();

    for values in [json!({}), json!({ field.as_str(): [] })] {
        add(&app, &user, &books, values)
            .await
            .assert_invalid_messages(&[(&format!("values.{field}"), "errors.required")]);
    }
    let sent = send(&app, &user).await;
    add(&app, &user, &books, json!({ field.as_str(): [sent] }))
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn ten_images_of_ten_megabytes_are_saved_in_the_same_form(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let (_, photos, _) = books().await?;
    // What a phone adds after the image counts too.
    let mut heavy = picture(ImageFormat::Jpeg);
    heavy.resize(10 * 1024 * 1024, 0);

    let mut ids = Vec::new();
    for _ in 0..10 {
        let sent = app
            .post("/sent-images")
            .acting_as(&user)
            .attach("image", Attachment::from_data(heavy.clone(), "photo.jpg"))
            .await;
        ids.push(sent.json()["id"].as_str().expect("an id").parse().expect("a ULID"));
    }
    let item = item_with(&app, &user, &photos, &ids).await?;

    assert_eq!(ids_of(&item), ids);
    assert_eq!(image_count().await?, 10);

    Ok(())
}

#[laravel::test]
async fn a_copy_gets_its_own_files(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let other = User::factory().admin().create().await?;
    let (books, photos, _) = books().await?;
    let [first, second, added] = send_several(&app, &user).await;
    let item = item_with(&app, &user, &photos, &[first, second]).await?;
    let copy = async |user: &User, ids: &[Ulid]| {
        app.post("/items")
            .acting_as(user)
            .json(json!({
                "item_type_id": books.id, "values": { photos.id.to_string(): ids }, "copy_galleries_from": item.id,
            }))
            .await
    };

    // Someone else's original is as good as none, and a refusal makes no file.
    copy(&other, &[first])
        .await
        .assert_invalid_messages(&[(&format!("values.{}.0", photos.id), "errors.image_gone")]);
    copy(&user, &[first, str::ulid()])
        .await
        .assert_invalid(&[&format!("values.{}.1", photos.id)]);
    assert_eq!(image_count().await?, 3);

    copy(&user, &[second, added, first]).await.assert_redirect();
    let copied = Item::query().filter(Item::id.ne(item.id)).first_or_fail().await?;
    let ids = ids_of(&copied);
    assert_eq!(ids.len(), 3);
    assert_eq!(ids[1], added);
    assert!(!ids.contains(&first) && !ids.contains(&second));
    assert_eq!(image_count().await?, 5);
    assert_eq!(
        last_activity().await?.properties["galleries"][photos.id.to_string()]["added"],
        json!(3)
    );

    app.delete(format!("/items/{}", item.id))
        .acting_as(&user)
        .await
        .assert_redirect();
    assert_eq!(image_count().await?, 3);
    app.get(format!("/items/{}/images/{}/128", copied.id, ids[0]))
        .acting_as(&user)
        .await
        .assert_ok();

    // Entities, whoever added them.
    let (authors, portraits) = authors().await?;
    let author = entity_with(&user, &portraits, 1).await?;
    let portrait = author.images().next().expect("an image").id;
    app.post("/entities")
        .acting_as(&other)
        .json(json!({
            "entity_type_id": authors.id, "values": { portraits.id.to_string(): [portrait] },
            "copy_galleries_from": author.id,
        }))
        .await
        .assert_ok();
    assert_eq!(image_count().await?, 5);

    Ok(())
}

#[laravel::test]
async fn a_save_that_fails_keeps_what_was_sent_and_leaves_no_copy(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let (_, photos, _) = books().await?;
    let [saved, sent] = send_several(&app, &user).await;
    let item = item_with(&app, &user, &photos, &[saved]).await?;
    let before = image_files().await?;

    let failed: laravel::Result<()> = db::transaction(async |_| {
        let values = SentValues::from(HashMap::from([(photos.id.to_string(), json!([sent, saved]))]))
            .by(&user)
            .copied_from(Some(item.id));
        items::create(&user, photos.item_type_id, values, ImageChange::Keep, None).await?;
        assert_eq!(image_count().await?, 3);

        Err(laravel::abort(500))
    })
    .await;

    assert!(failed.is_err());
    // The files go in the background; listing them fails while a folder is on its way out.
    for _ in 0..100 {
        if image_files().await.is_ok_and(|left| left == before) {
            break;
        }
        laravel::task::sleep(20.milliseconds()).await;
    }
    assert_eq!(image_files().await?, before);
    assert_eq!(SentImage::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn deleting_what_has_the_images_deletes_their_files(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().admin().create().await?;
    let (books, photos, damage) = books().await?;
    let mut items = Vec::new();
    for _ in 0..4 {
        let [first, second, third] = send_several(&app, &user).await;
        add(
            &app,
            &user,
            &books,
            json!({ photos.id.to_string(): [first, second], damage.id.to_string(): [third] }),
        )
        .await
        .assert_redirect();
        items.push(Item::query().order_by(Item::id.desc()).first_or_fail().await?);
    }
    assert_eq!(image_count().await?, 12);

    app.delete(format!("/items/{}", items[0].id))
        .acting_as(&user)
        .await
        .assert_redirect();
    assert_eq!(image_count().await?, 9);
    app.delete("/items/bulk")
        .acting_as(&user)
        .json(json!({ "ids": [items[1].id, items[2].id] }))
        .await
        .assert_redirect();
    assert_eq!(image_count().await?, 3);
    item_types::delete(books).await?;
    assert_eq!(image_count().await?, 0);

    let (authors, portraits) = authors().await?;
    let author = entity_with(&user, &portraits, 2).await?;
    let kept = entity_with(&user, &portraits, 1).await?;
    let merged = entity_with(&user, &portraits, 3).await?;
    app.post(format!("/entities/{}/merge", kept.id))
        .acting_as(&user)
        .json(json!({ "with": merged.id }))
        .await
        .assert_redirect();
    assert_eq!(image_count().await?, 3);
    app.delete(format!("/entities/{}", author.id))
        .acting_as(&user)
        .await
        .assert_redirect();
    assert_eq!(image_count().await?, 1);
    entity_types::delete(authors).await?;
    assert_eq!(image_count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn deleting_a_gallery_asks_first_then_deletes_the_images_of_every_user(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let admin = User::factory().admin().create().await?;
    let other = User::factory().create().await?;
    let (books, photos, damage) = books().await?;
    let [first, second] = send_several(&app, &admin).await;
    let kept = send(&app, &admin).await;
    add(
        &app,
        &admin,
        &books,
        json!({ photos.id.to_string(): [first, second], damage.id.to_string(): [kept] }),
    )
    .await
    .assert_redirect();
    let others = send(&app, &other).await;
    let item = item_with(&app, &other, &photos, &[others]).await?;
    let fields = fields_without(&books.properties().get().await?, photos.id);
    let save = async |accepted: Value| {
        app.put(format!("/item-types/{}/properties", books.id))
            .acting_as(&admin)
            .json(json!({ "properties": fields, "delete_images": accepted }))
            .await
    };

    app.get("/item-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals(
            "galleryImageCounts",
            json!({ photos.id.to_string(): 3, damage.id.to_string(): 1 }),
        )
        // Not several entities.
        .equals("severalValuesItemCounts", json!({}));
    for accepted in [
        json!([]),
        json!([{ "property": photos.id, "count": 2 }]),
        json!([{ "property": damage.id, "count": 9 }]),
    ] {
        save(accepted)
            .await
            .assert_invalid_messages(&[(&format!("images.{}", photos.id), "3")]);
    }
    assert_eq!(image_count().await?, 4);

    save(json!([{ "property": photos.id, "count": 3 }]))
        .await
        .assert_redirect_to("/item-types");
    assert_eq!(image_files().await?.len(), FILES);
    assert!(image_files().await?[0].contains(&kept.to_string()));
    assert!(Item::find_or_fail(item.id).await?.values.is_empty());
    let entries = activities().await?;
    let entry = entries
        .iter()
        .find(|entry| entry.event.as_deref() == Some("deleted"))
        .expect("the entry of the property");
    assert_eq!(entry.properties["values_deleted"], json!(2));

    Ok(())
}

#[laravel::test]
async fn a_shared_gallery_leaves_only_the_type_that_removes_it(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let admin = User::factory().admin().create().await?;
    let shared = create!(SharedProperty {
        label: "Photos",
        slug: "photos",
        kind: PropertyKind::Gallery,
        rules: Some(at_most(10)),
    })
    .await?;
    let mut types = Vec::new();
    for slug in ["books", "films"] {
        let item_type = create!(ItemType::factory() { slug }).await?;
        create!(item_type.properties() {
            label: "Title", slug: "title", kind: PropertyKind::Text, required: false, position: 0,
        })
        .await?;
        let photos = create!(item_type.properties() {
            shared_property_id: Some(shared.id),
            label: "Photos",
            slug: "photos",
            kind: PropertyKind::Gallery,
            required: false,
            rules: Some(at_most(10)),
            position: 1,
        })
        .await?;
        let sent = send(&app, &admin).await;
        item_with(&app, &admin, &photos, &[sent]).await?;
        types.push((item_type, photos));
    }

    let (books, photos) = &types[0];
    app.put(format!("/item-types/{}/properties", books.id))
        .acting_as(&admin)
        .json(json!({
            "properties": fields_without(&books.properties().get().await?, photos.id),
            "delete_images": [{ "property": photos.id, "count": 1 }],
        }))
        .await
        .assert_redirect_to("/item-types");
    assert_eq!(image_count().await?, 1);

    // The other type keeps its gallery, which can't become anything else.
    let change = |kind: &str, rules: Value| json!({ "property": { "label": "Photos", "slug": "photos", "kind": kind, "rules": rules } });
    let path = format!("/item-types/shared-properties/{}", shared.id);
    app.put(&path)
        .acting_as(&admin)
        .json(change("text", Value::Null))
        .await
        .assert_invalid(&["property.kind"]);
    app.put(&path)
        .acting_as(&admin)
        .json(change("gallery", json!({ "max_images": 3 })))
        .await
        .assert_redirect_to("/item-types");
    let films = ItemTypeProperty::find_or_fail(types[1].1.id).await?;
    assert_eq!(films.rules, Some(at_most(3)));

    Ok(())
}

#[laravel::test]
async fn the_gallery_of_an_entity_type_is_deleted_the_same_way(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let admin = User::factory().admin().create().await?;
    let (authors, photos) = authors().await?;
    let author = entity_with(&admin, &photos, 2).await?;
    let save = async |accepted: u64| {
        app.put(format!("/entity-types/{}/properties", authors.id))
            .acting_as(&admin)
            .json(json!({
                "properties": [{ "label": "Name", "slug": "name", "kind": "text" }],
                "delete_images": [{ "property": photos.id, "count": accepted }],
            }))
            .await
    };

    save(1)
        .await
        .assert_invalid_messages(&[(&format!("images.{}", photos.id), "2")]);
    save(2).await.assert_redirect_to("/entity-types");
    assert_eq!(image_count().await?, 0);
    assert!(Entity::find_or_fail(author.id).await?.values.is_empty());

    Ok(())
}

#[laravel::test]
async fn an_image_never_saved_is_deleted_after_a_day(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let gone = User::factory().create().await?;
    let (_, photos, _) = books().await?;
    let saved = send(&app, &user).await;
    item_with(&app, &user, &photos, &[saved]).await?;
    send(&app, &user).await;
    send(&app, &gone).await;
    gone.delete().await?;
    app.travel(23.hours());
    let recent = send(&app, &user).await;

    galleries::prune().await?;
    assert_eq!(image_count().await?, 4);

    app.travel(2.hours());
    galleries::prune().await?;

    // Only the one that is saved, and the one just sent.
    assert_eq!(image_count().await?, 2);
    let waiting = SentImage::query().get().await?;
    assert_eq!(waiting.iter().map(|sent| sent.id).collect::<Vec<_>>(), [recent]);
    assert!(
        image_files()
            .await?
            .iter()
            .any(|file| file.contains(&saved.to_string()))
    );

    Ok(())
}

#[laravel::test]
async fn the_maximum_is_from_1_to_50_and_10_by_default(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let mut books = ItemType::factory().create().await?;
    let save = async |rules: Value| {
        app.put(format!("/item-types/{}/properties", books.id))
            .acting_as(&admin)
            .json(json!({ "properties": [{
                "label": "Photos", "slug": "photos", "kind": "gallery", "rules": rules, "sortable": true,
            }] }))
            .await
    };
    for most in [0, 51] {
        save(json!({ "max_images": most }))
            .await
            .assert_invalid_messages(&[("properties.0.rules.max_images", "errors.between?min=1&max=50")]);
    }
    for (rules, most) in [(json!({ "max_images": 50, "min": 3 }), 50), (Value::Null, 10)] {
        save(rules).await.assert_redirect_to("/item-types");
        let photos = books.properties().first_or_fail().await?;
        assert_eq!(photos.rules, Some(at_most(most)));
        assert!(!photos.filterable && !photos.sortable);
    }

    // It isn't associated with an entity either.
    let (authors, _) = authors().await?;
    app.put(format!("/item-types/{}/properties", books.id))
        .acting_as(&admin)
        .json(json!({ "properties": [{
            "label": "Actors", "slug": "actors", "kind": "entity", "entity_type_id": authors.id, "multiple": true,
            "link_value": { "label": "Photos", "kind": "gallery" },
        }] }))
        .await
        .assert_invalid(&["properties.0.link_value.kind"]);
    books.load(ItemType::properties).await?;
    assert_eq!(books.properties[0].slug, "photos");

    Ok(())
}

#[laravel::test]
async fn a_gallery_goes_in_the_wide_area_only(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (mut books, photos, mut damage) = books().await?;
    update!(damage {
        kind: PropertyKind::Text,
        rules: None::<PropertyRules>
    })
    .await?;
    let save = async |layout: Value| {
        app.put(format!("/item-types/{}/layout", books.id))
            .acting_as(&admin)
            .json(json!({ "layout": layout }))
            .await
    };

    save(json!({ "left": ["photos"] }))
        .await
        .assert_invalid_messages(&[("layout.left.0", "errors.layout_gallery_column")]);
    save(json!({ "right": ["damage", "photos"] }))
        .await
        .assert_invalid_messages(&[("layout.right.1", "errors.layout_gallery_column")]);
    save(json!({ "left": ["damage"], "wide": ["photos"] }))
        .await
        .assert_redirect_to("/item-types");

    // A property that becomes a gallery leaves its column.
    app.put(format!("/item-types/{}/properties", books.id))
        .acting_as(&admin)
        .json(json!({ "properties": [
            { "id": photos.id, "label": "Photos", "slug": "photos", "kind": "gallery" },
            { "id": damage.id, "label": "Damage", "slug": "damage", "kind": "gallery" },
        ] }))
        .await
        .assert_redirect_to("/item-types");
    books = ItemType::find_or_fail(books.id).await?;
    let layout = books.layout.expect("a layout");
    assert!(layout.left.is_empty());
    assert_eq!(layout.wide, [photos.id]);

    Ok(())
}

#[laravel::test]
async fn a_gallery_is_filtered_by_whether_it_has_an_image_and_never_edited_for_several_items(
    app: Application,
) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let (_, mut photos, _) = books().await?;
    update!(photos { filterable: true }).await?;
    let sent = send(&app, &user).await;
    let filled = item_with(&app, &user, &photos, &[sent]).await?;
    let empty = item_with(&app, &user, &photos, &[]).await?;

    for (filter, expected) in [
        ("[is]=empty", vec![empty.id]),
        ("[is]=filled", vec![filled.id]),
        ("=photo", vec![empty.id, filled.id]),
    ] {
        let page = app
            .get(format!("/collection/books?filters[photos]{filter}"))
            .acting_as(&user)
            .await;
        let items = page.assert_inertia().prop("items.data").expect("items").clone();
        let ids: Vec<_> = items
            .as_array()
            .expect("a list")
            .iter()
            .map(|item| item["id"].clone())
            .collect();
        assert_eq!(json!(ids), json!(expected), "{filter}");
    }

    for action in ["replace", "empty"] {
        app.put("/items/bulk")
            .acting_as(&user)
            .json(json!({ "ids": [filled.id], "property_id": photos.id, "action": action, "value": [sent] }))
            .await
            .assert_invalid(&["property_id"]);
    }
    // What the page knows of a selected item has only its links.
    let selected = app
        .post("/items/selection")
        .acting_as(&user)
        .json(json!({ "ids": [filled.id] }))
        .await;
    assert!(!selected.text().contains(&sent.to_string()), "{}", selected.text());

    Ok(())
}

#[laravel::test]
async fn the_images_regenerate_command_makes_those_of_galleries_again(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let (_, photos, _) = books().await?;
    let (_, portraits) = authors().await?;
    let [first, second, waiting] = send_several(&app, &user).await;
    let item = item_with(&app, &user, &photos, &[first, second]).await?;
    entity_with(&user, &portraits, 1).await?;
    let made = image_files().await?;
    for file in made.iter().filter(|file| file.ends_with("/256.webp")) {
        storage::delete(file).await?;
    }

    app.command("images:regenerate")
        .await
        .assert_successful()
        .assert_error_output_contains("4 images regenerated.");
    assert_eq!(image_files().await?, made);

    storage::delete(&format!("images/{second}/original.png")).await?;
    storage::delete(&format!("images/{waiting}/original.png")).await?;
    app.command("images:regenerate")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains(&format!("Item {} (Book", item.id))
        .assert_error_output_contains(&format!("images/{second}/original.png"))
        .assert_error_output_contains(&format!("Image {waiting}, not saved yet"))
        .assert_error_output_contains("2 images regenerated, 2 failed.");

    Ok(())
}

use std::io::Cursor;

use app::actions::images::{self, ImageChange, Regeneration};
use app::actions::{item_types, items};
use app::models::{Image, Item, ItemType, ItemTypeProperty, PropertyKind, User};
use app::testing::{activities, image_files, last_activity};
use image::{DynamicImage, ImageFormat, Rgb, RgbImage};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::str::Ulid;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Books: Title (text, required), Year (number) and Read (yes/no).
async fn books() -> laravel::Result<(ItemType, [ItemTypeProperty; 3])> {
    let item_type = create!(ItemType::factory() { singular: "Book" }).await?;
    let property = async |label: &str, kind, required, position| {
        create!(item_type.properties() {
            label,
            slug: label.to_lowercase(),
            kind,
            required,
            position,
        })
        .await
    };
    let properties = [
        property("Title", PropertyKind::Text, true, 0).await?,
        property("Year", PropertyKind::Number, false, 1).await?,
        property("Read", PropertyKind::Boolean, false, 2).await?,
    ];

    Ok((item_type, properties))
}

/// A picture whose left half is red and right half blue.
fn picture(width: u32, height: u32, format: ImageFormat) -> Vec<u8> {
    let pixels = RgbImage::from_fn(width, height, |x, _| {
        Rgb(if x < width / 2 { [255, 0, 0] } else { [0, 0, 255] })
    });
    let mut contents = Cursor::new(Vec::new());
    DynamicImage::ImageRgb8(pixels)
        .write_to(&mut contents, format)
        .expect("an encoded picture");

    contents.into_inner()
}

/// A phone's photo: `picture` as JPEG, with the EXIF orientation that turns it a quarter clockwise, and what a
/// phone adds after the image.
fn turned_photo(width: u32, height: u32) -> Vec<u8> {
    let exif = b"Exif\0\0MM\0\x2a\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0";
    let jpeg = picture(width, height, ImageFormat::Jpeg);
    let length = u16::try_from(exif.len() + 2).expect("a short segment").to_be_bytes();

    [&jpeg[..2], &[0xff, 0xe1], &length, exif, &jpeg[2..], b"a short video"].concat()
}

/// 800 × 1,200 px, its left half red and its right half blue, like [`picture`].
const AVIF: &[u8] = include_bytes!("fixtures/images/cover.avif");

/// 8,100 × 8,000 px, over the limit in a tiny file.
const OVERSIZED_AVIF: &[u8] = include_bytes!("fixtures/images/oversized.avif");

/// [`OVERSIZED_AVIF`], whose header says 100 × 100 px.
fn lying_avif() -> Vec<u8> {
    let mut avif = OVERSIZED_AVIF.to_vec();
    let size = avif
        .windows(4)
        .position(|window| window == b"ispe")
        .expect("the size in the header")
        + 8;
    avif[size..size + 4].copy_from_slice(&100_u32.to_be_bytes());
    avif[size + 4..size + 8].copy_from_slice(&100_u32.to_be_bytes());

    avif
}

/// A picture that lacks its last tenth, like a download that stopped.
fn cut(format: ImageFormat) -> Vec<u8> {
    let mut contents = match format {
        ImageFormat::Avif => AVIF.to_vec(),
        _ => picture(300, 300, format),
    };
    contents.truncate(contents.len() * 9 / 10);

    contents
}

/// A tiny PNG whose header says 10,000 × 10,000 px.
fn oversized_png() -> Vec<u8> {
    let mut png = picture(1, 1, ImageFormat::Png);
    let mut header = b"IHDR".to_vec();
    header.extend(10_000_u32.to_be_bytes());
    header.extend(10_000_u32.to_be_bytes());
    header.extend(&png[24..29]);
    let checksum = header.iter().fold(u32::MAX, |sum, byte| {
        (0..8).fold(sum ^ u32::from(*byte), |sum, _| {
            (sum >> 1) ^ (0xedb8_8320 & (sum & 1).wrapping_neg())
        })
    });
    png.splice(12..29, header);
    png.splice(29..33, (!checksum).to_be_bytes());

    png
}

async fn add(app: &Application, user: &User, contents: Vec<u8>) -> laravel::Result<Item> {
    let (books, [title, ..]) = books().await?;

    app.post("/items")
        .acting_as(user)
        .form([
            ("item_type_id", books.id.to_string()),
            ("values", json!({ title.id.to_string(): "Dune" }).to_string()),
        ])
        .attach("image", Attachment::from_data(contents, "cover"))
        .await
        .assert_redirect_to("/");

    Item::query().first_or_fail().await
}

/// Add an item with the values of `original` and a copy of the image of the item `source`, as the form does.
async fn copy_of(app: &Application, user: &User, original: &Item, source: Ulid) -> laravel::Result<Item> {
    app.post("/items")
        .acting_as(user)
        .json(json!({ "item_type_id": original.item_type_id, "values": values(original)?, "copy_image_from": source }))
        .await
        .assert_redirect_to("/");

    Item::query().filter(Item::id.ne(original.id)).first_or_fail().await
}

async fn assert_files_become(expected: &[String]) -> laravel::Result<()> {
    // The files go in the background; listing them fails while a folder is on its way out.
    for _ in 0..100 {
        if image_files().await.is_ok_and(|left| left == expected) {
            return Ok(());
        }
        laravel::task::sleep(20.milliseconds()).await;
    }
    panic!("files are left: {:?}", image_files().await?);
}

/// The values of `item`, as a form sends them again.
fn values(item: &Item) -> laravel::Result<Value> {
    Ok(serde_json::to_value(&*item.values)?)
}

fn image_of(item: &Item) -> &Image {
    item.image.as_ref().expect("an image")
}

/// An item with an image, saved without a form.
async fn with_image(contents: Vec<u8>) -> laravel::Result<Item> {
    let (image, _) = images::apply(ImageChange::Replace(contents), None).await?;

    create!(Item::factory() { image }).await
}

fn path_to(item: &Item, file: &str) -> String {
    format!("images/{}/{file}", image_of(item).id)
}

/// The narrowest reduced image of `item`.
async fn reduced_of(item: &Item) -> laravel::Result<DynamicImage> {
    let contents = storage::get(&path_to(item, "128.webp")).await?;

    Ok(image::load_from_memory(&contents).expect("a readable image"))
}

fn assert_red(pixel: &Rgb<u8>) {
    assert!(pixel[0] > 200 && pixel[2] < 60, "not red: {pixel:?}");
}

fn assert_blue(pixel: &Rgb<u8>) {
    assert!(pixel[2] > 200 && pixel[0] < 60, "not blue: {pixel:?}");
}

#[laravel::test]
async fn an_image_is_kept_as_uploaded_and_reduced_to_each_width(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = User::factory().create().await?;

    for (contents, extension) in [
        (picture(800, 1200, ImageFormat::Jpeg), "jpg"),
        (picture(800, 1200, ImageFormat::Png), "png"),
        (picture(800, 1200, ImageFormat::WebP), "webp"),
        (AVIF.to_vec(), "avif"),
        (include_bytes!("fixtures/images/ten-bit.avif").to_vec(), "avif"),
    ] {
        let (image, event) = images::apply(ImageChange::Replace(contents.clone()), None).await?;
        let image = image.expect("an image");

        assert_eq!(event, Some("added"));
        assert_eq!(
            (image.extension.as_str(), image.width, image.height),
            (extension, 800, 1200)
        );
        disk.assert_contents(&format!("images/{}/original.{extension}", image.id), contents)
            .await;
        // The original is narrower than the last one, so that file keeps its width.
        for (file, width, height) in [(128, 128, 192), (256, 256, 384), (384, 384, 576), (1280, 800, 1200)] {
            let reduced = storage::get(&format!("images/{}/{file}.webp", image.id)).await?;
            assert_eq!(image::guess_format(&reduced).ok(), Some(ImageFormat::WebP));
            let reduced = image::load_from_memory(&reduced).expect("a readable image");
            assert_eq!((reduced.width(), reduced.height()), (width, height));
            let reduced = reduced.into_rgb8();
            assert_red(reduced.get_pixel(width / 4, height / 2));
            assert_blue(reduced.get_pixel(width * 3 / 4, height / 2));
        }
    }

    // One narrower than a width isn't enlarged.
    let item = add(&app, &user, picture(200, 100, ImageFormat::Png)).await?;
    let widest = storage::get(&format!("images/{}/384.webp", image_of(&item).id)).await?;
    let widest = image::load_from_memory(&widest).expect("a readable image");
    assert_eq!((widest.width(), widest.height()), (200, 100));

    let (wide, _) = images::apply(ImageChange::Replace(picture(1600, 800, ImageFormat::Png)), None).await?;
    let largest = storage::get(&format!("images/{}/1280.webp", wide.expect("an image").id)).await?;
    let largest = image::load_from_memory(&largest).expect("a readable image");
    assert_eq!((largest.width(), largest.height()), (1280, 640));

    // One too high for a WebP at that width is narrower, rather than refused.
    let (high, _) = images::apply(ImageChange::Replace(picture(400, 16_500, ImageFormat::Png)), None).await?;
    let largest = storage::get(&format!("images/{}/1280.webp", high.expect("an image").id)).await?;
    let largest = image::load_from_memory(&largest).expect("a readable image");
    assert_eq!((largest.width(), largest.height()), (397, 16_377));

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("items.data.0.image.id", image_of(&item).id.to_string())
        .equals("items.data.0.image.width", 200)
        .equals("items.data.0.image.height", 100)
        .missing("items.data.0.image.extension");

    Ok(())
}

#[laravel::test]
async fn a_phones_photo_stands_upright_without_metadata(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;

    let item = add(&app, &user, turned_photo(600, 400)).await?;

    let image = image_of(&item);
    assert_eq!((image.width, image.height), (400, 600));
    let contents = storage::get(&format!("images/{}/128.webp", image.id)).await?;
    for chunk in [b"EXIF", b"XMP ", b"ICCP"] {
        assert!(!contents.windows(4).any(|window| window == chunk));
    }
    let reduced = image::load_from_memory(&contents)
        .expect("a readable image")
        .into_rgb8();
    assert_eq!(reduced.dimensions(), (128, 192));
    // The left half is now at the top, and the right half under it.
    assert_red(reduced.get_pixel(64, 20));
    assert_blue(reduced.get_pixel(64, 170));

    Ok(())
}

#[laravel::test]
async fn an_avif_is_turned_and_mirrored_as_it_asks(_app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;

    let turned = with_image(include_bytes!("fixtures/images/turned.avif").to_vec()).await?;
    assert_eq!((image_of(&turned).width, image_of(&turned).height), (400, 600));
    let reduced = reduced_of(&turned).await?.into_rgb8();
    assert_eq!(reduced.dimensions(), (128, 192));
    assert_red(reduced.get_pixel(64, 20));
    assert_blue(reduced.get_pixel(64, 170));

    let mirrored = with_image(include_bytes!("fixtures/images/mirrored.avif").to_vec()).await?;
    assert_eq!((image_of(&mirrored).width, image_of(&mirrored).height), (600, 400));
    let reduced = reduced_of(&mirrored).await?.into_rgb8();
    assert_blue(reduced.get_pixel(20, 40));
    assert_red(reduced.get_pixel(110, 40));

    Ok(())
}

#[laravel::test]
async fn an_avif_with_an_unknown_colour_profile_keeps_its_colours(_app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;

    let item = with_image(include_bytes!("fixtures/images/unknown-profile.avif").to_vec()).await?;

    let reduced = reduced_of(&item).await?.into_rgb8();
    assert_red(reduced.get_pixel(10, 20));
    assert_blue(reduced.get_pixel(50, 20));

    Ok(())
}

#[laravel::test]
async fn a_transparent_avif_stays_transparent(_app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;

    let item = with_image(include_bytes!("fixtures/images/transparent.avif").to_vec()).await?;

    let reduced = reduced_of(&item).await?;
    assert!(reduced.color().has_alpha());
    let reduced = reduced.into_rgba8();
    assert_eq!(reduced.get_pixel(64, 20)[3], 255, "the top half is opaque");
    assert_eq!(reduced.get_pixel(64, 110)[3], 0, "the bottom half is transparent");

    Ok(())
}

#[laravel::test]
async fn the_page_learns_the_image_of_the_item_just_added(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let (books, [title, ..]) = books().await?;

    app.post("/items")
        .acting_as(&user)
        .form([
            ("item_type_id", books.id.to_string()),
            ("values", json!({ title.id.to_string(): "Dune" }).to_string()),
        ])
        .attach("image", Attachment::fake_image("cover.png", 300, 400))
        .follow_redirects()
        .await
        .assert_inertia()
        .has_flash("added.image.id")
        .flash("added.image.height", 400);

    Ok(())
}

#[laravel::test]
async fn values_are_saved_the_same_with_and_without_an_image(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let (books, [title, year, read]) = books().await?;
    let sent = json!({
        title.id.to_string(): "  Dune ",
        year.id.to_string(): 1965,
        read.id.to_string(): false,
    });

    app.post("/items")
        .acting_as(&user)
        .json(json!({ "item_type_id": books.id, "values": &sent }))
        .await
        .assert_redirect_to("/");
    let without = Item::query().first_or_fail().await?;
    app.put(format!("/items/{}", without.id))
        .acting_as(&user)
        .form([("values", sent.to_string())])
        .attach("image", Attachment::fake_image("cover.png", 300, 300))
        .await
        .assert_redirect_to("/");

    let with = Item::find_or_fail(without.id).await?;
    assert!(with.image.is_some());
    assert_eq!(values(&with)?, values(&without)?);
    assert_eq!(
        values(&with)?,
        json!({ title.id.to_string(): "Dune", year.id.to_string(): 1965, read.id.to_string(): false })
    );

    app.post("/items")
        .acting_as(&user)
        .form([("item_type_id", books.id.to_string()), ("values", "{".to_owned())])
        .attach("image", Attachment::fake_image("cover.png", 300, 300))
        .await
        .assert_invalid_messages(&[("values", "errors.invalid")]);

    Ok(())
}

#[laravel::test]
async fn an_edit_keeps_replaces_or_removes_the_image_and_deletes_its_files(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let item = add(&app, &user, picture(300, 300, ImageFormat::Png)).await?;
    let first = image_of(&item).id;
    let path = format!("/items/{}", item.id);
    assert_eq!(last_activity().await?.properties["image"], json!("added"));
    assert_eq!(image_files().await?.len(), 5);

    // An edit of the values alone.
    let title = item.values.keys().next().expect("a title").to_string();
    app.put(&path)
        .acting_as(&user)
        .json(json!({ "values": { &title: "Dune Messiah" } }))
        .await
        .assert_redirect_to("/");
    let kept = Item::find_or_fail(item.id).await?;
    assert_eq!(image_of(&kept).id, first);
    assert_eq!(last_activity().await?.properties.get("image"), None);

    // A file wins over `remove_image`.
    app.put(&path)
        .acting_as(&user)
        .form([
            ("values", values(&kept)?.to_string()),
            ("remove_image", "true".to_owned()),
        ])
        .attach("image", Attachment::fake_image("cover.png", 200, 200))
        .await
        .assert_redirect_to("/");
    let replaced = Item::find_or_fail(item.id).await?;
    let second = image_of(&replaced).id;
    assert_ne!(second, first);
    let activity = last_activity().await?;
    assert_eq!(activity.event.as_deref(), Some("updated"));
    assert_eq!(activity.properties["image"], json!("replaced"));
    assert_eq!(activity.properties["singular"], json!("Book"));
    let left = image_files().await?;
    assert_eq!(left.len(), 5);
    assert!(
        left.iter().all(|file| file.starts_with(&format!("images/{second}/"))),
        "only the new image's files are left: {left:?}"
    );

    app.put(&path)
        .acting_as(&user)
        .json(json!({ "values": values(&kept)?, "remove_image": true }))
        .await
        .assert_redirect_to("/");
    assert_eq!(Item::find_or_fail(item.id).await?.image, None);
    let removed = last_activity().await?;
    assert_eq!(removed.properties["image"], json!("removed"));
    assert!(image_files().await?.is_empty());

    // Nothing changed: no entry.
    app.put(&path)
        .acting_as(&user)
        .json(json!({ "values": values(&kept)?, "remove_image": true }))
        .await
        .assert_redirect_to("/");
    assert_eq!(last_activity().await?.id, removed.id);

    Ok(())
}

#[laravel::test]
async fn only_accepted_images_are_saved(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let (books, [title, ..]) = books().await?;
    let accepted = picture(300, 300, ImageFormat::Png);
    let mut heavy = picture(10, 10, ImageFormat::Jpeg);
    heavy.resize(10 * 1024 * 1024 + 1, 0);
    let mut heavy_avif = AVIF.to_vec();
    heavy_avif.resize(10 * 1024 * 1024 + 1, 0);
    let post = async |values: Value, contents: Vec<u8>| {
        app.post("/items")
            .acting_as(&user)
            .form([("item_type_id", books.id.to_string()), ("values", values.to_string())])
            .attach("image", Attachment::from_data(contents, "cover.jpg"))
            .await
    };

    for (contents, message) in [
        (
            b"GIF89a\x01\0\x01\0\x80\0\0\0\0\0\xff\xff\xff,\0\0\0\0\x01\0\x01\0\0\x02\x02D\x01\0;".to_vec(),
            "errors.image_type",
        ),
        (b"Not an image at all.".to_vec(), "errors.image_type"),
        (
            include_bytes!("fixtures/images/animated.avif").to_vec(),
            "errors.image_type",
        ),
        (
            include_bytes!("fixtures/images/photo.heic").to_vec(),
            "errors.image_type",
        ),
        (heavy, "errors.image_size"),
        (heavy_avif, "errors.image_size"),
        (cut(ImageFormat::Jpeg), "errors.image_unreadable"),
        (cut(ImageFormat::Png), "errors.image_unreadable"),
        (cut(ImageFormat::WebP), "errors.image_unreadable"),
        (cut(ImageFormat::Avif), "errors.image_unreadable"),
        (oversized_png(), "errors.image_unreadable"),
        (OVERSIZED_AVIF.to_vec(), "errors.image_unreadable"),
        (lying_avif(), "errors.image_unreadable"),
    ] {
        post(json!({ title.id.to_string(): "Dune" }), contents)
            .await
            .assert_invalid_messages(&[("image", message)]);
    }

    // The values are checked before the files are made.
    post(json!({}), accepted)
        .await
        .assert_invalid_messages(&[(format!("values.{}", title.id).as_str(), "errors.required")]);

    assert_eq!(Item::query().count().await?, 0);
    assert!(image_files().await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_save_that_fails_leaves_no_file_and_keeps_the_previous_image(_app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let contents = picture(300, 300, ImageFormat::Png);
    let (current, _) = images::apply(ImageChange::Replace(contents.clone()), None).await?;
    let before = image_files().await?;

    let failed: laravel::Result<()> = laravel::db::transaction(async |_| {
        images::apply(ImageChange::Replace(contents.clone()), current.clone()).await?;
        assert_eq!(image_files().await?.len(), 10);

        Err(laravel::abort(500))
    })
    .await;

    assert!(failed.is_err());
    assert_files_become(&before).await
}

#[laravel::test]
async fn deleting_an_item_or_its_type_deletes_the_files(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let dune = add(&app, &user, picture(300, 300, ImageFormat::Png)).await?;

    app.delete(format!("/items/{}", dune.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/");
    assert!(image_files().await?.is_empty());
    let deleted = last_activity().await?;
    assert_eq!(deleted.event.as_deref(), Some("deleted"));
    assert_eq!(deleted.properties.get("image"), None);

    let foundation = add(&app, &user, picture(300, 300, ImageFormat::Png)).await?;
    assert_eq!(image_files().await?.len(), 5);
    item_types::delete(ItemType::find_or_fail(foundation.item_type_id).await?).await?;
    assert_eq!(Item::query().count().await?, 0);
    assert!(image_files().await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn only_the_owner_gets_the_reduced_images_of_an_item(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let other = User::factory().admin().create().await?;
    let item = add(&app, &user, picture(300, 300, ImageFormat::Png)).await?;
    let id = image_of(&item).id;
    let path = format!("/items/{}/images/{id}", item.id);

    for width in images::WIDTHS {
        let path = format!("{path}/{width}");
        app.get(&path)
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_header("content-type", "image/webp")
            .assert_header("cache-control", "private, max-age=31536000, immutable");
        app.get(&path).acting_as(&other).await.assert_forbidden();
        app.get(&path).await.assert_redirect_to("/login");
    }

    // One saved before a width existed has no such file until `images:regenerate`, and no browser keeps that answer.
    storage::delete(&path_to(&item, "1280.webp")).await?;
    app.get(format!("{path}/1280"))
        .acting_as(&user)
        .await
        .assert_not_found()
        .assert_header_missing("cache-control");

    for missing in [
        format!("{path}/300"),
        format!("{path}/original"),
        format!("/items/{}/images/{}/256", item.id, item.id),
    ] {
        app.get(missing).acting_as(&user).await.assert_not_found();
    }

    Ok(())
}

#[laravel::test]
async fn the_images_regenerate_command_makes_every_reduced_image_again(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    // Over the 8 MB that `storage::get` reads.
    let mut heavy = picture(800, 1200, ImageFormat::Jpeg);
    heavy.resize(9 * 1024 * 1024, 0);
    let webp = picture(300, 300, ImageFormat::WebP);
    let lost = with_image(heavy.clone()).await?;
    let narrower = with_image(webp.clone()).await?;
    let avif = with_image(AVIF.to_vec()).await?;
    Item::factory().create().await?;
    let made = image_files().await?;
    let rows = serde_json::to_value(Item::query().order_by(Item::id).get().await?)?;
    let entries = activities().await?.len();

    for width in images::WIDTHS {
        storage::delete(&path_to(&lost, &format!("{width}.webp"))).await?;
    }
    // As if the widths had been 64, 128 and 256.
    storage::delete(&path_to(&narrower, "384.webp")).await?;
    storage::put(&path_to(&narrower, "64.webp"), "a width no longer used").await?;
    storage::put(&path_to(&narrower, "128.webp"), "an older quality").await?;
    storage::delete(&path_to(&avif, "256.webp")).await?;

    app.command("images:regenerate")
        .await
        .assert_successful()
        .assert_error_output_contains("3 images regenerated.");

    assert_eq!(image_files().await?, made);
    for (item, width, size) in [
        (&lost, 384, (384, 576)),
        (&narrower, 128, (128, 128)),
        (&avif, 256, (256, 384)),
    ] {
        let reduced = storage::get(&path_to(item, &format!("{width}.webp"))).await?;
        let reduced = image::load_from_memory(&reduced).expect("a readable image");
        assert_eq!((reduced.width(), reduced.height()), size);
    }
    let original = storage::get_with_limit(&path_to(&lost, "original.jpg"), 10 * 1024 * 1024).await?;
    assert!(original == heavy, "the original changed");
    disk.assert_contents(&path_to(&narrower, "original.webp"), webp).await;
    disk.assert_contents(&path_to(&avif, "original.avif"), AVIF.to_vec())
        .await;
    assert_eq!(
        serde_json::to_value(Item::query().order_by(Item::id).get().await?)?,
        rows
    );
    assert_eq!(activities().await?.len(), entries);

    Ok(())
}

#[laravel::test]
async fn the_images_regenerate_command_reports_the_originals_it_cannot_use(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let missing = with_image(picture(300, 300, ImageFormat::Png)).await?;
    let damaged = with_image(picture(300, 300, ImageFormat::Png)).await?;
    let whole = with_image(picture(300, 300, ImageFormat::Png)).await?;
    storage::delete(&path_to(&missing, "original.png")).await?;
    storage::put(&path_to(&damaged, "original.png"), cut(ImageFormat::Png)).await?;
    for item in [&missing, &damaged, &whole] {
        storage::put(&path_to(item, "128.webp"), "as it was").await?;
    }

    app.command("images:regenerate")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains(&format!("Item {} (", missing.id))
        .assert_error_output_contains(&format!("is missing, {}", path_to(&missing, "original.png")))
        .assert_error_output_contains(&format!("Item {} (", damaged.id))
        .assert_error_output_contains(&format!("can't be read, {}", path_to(&damaged, "original.png")))
        .assert_error_output_contains("1 image regenerated, 2 failed.");

    for item in [&missing, &damaged] {
        disk.assert_contents(&path_to(item, "128.webp"), "as it was").await;
    }
    let remade = storage::get(&path_to(&whole, "128.webp")).await?;
    assert!(image::load_from_memory(&remade).is_ok());

    Ok(())
}

#[laravel::test]
async fn the_images_regenerate_command_succeeds_without_images(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    Item::factory().create().await?;

    app.command("images:regenerate")
        .await
        .assert_successful()
        .assert_error_output_contains("There is no image to regenerate.");

    Ok(())
}

/// What the command does with an item it read before the change.
#[laravel::test]
async fn an_image_replaced_or_removed_meanwhile_is_no_failure_and_stays_deleted(
    app: Application,
) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let item = add(&app, &user, picture(300, 300, ImageFormat::Png)).await?;
    let path = format!("/items/{}", item.id);

    app.put(&path)
        .acting_as(&user)
        .form([("values", values(&item)?.to_string())])
        .attach("image", Attachment::fake_image("cover.png", 200, 200))
        .await
        .assert_redirect_to("/");
    let replaced = image_files().await?;
    assert_eq!(items::regenerate_image(item.id).await?, Regeneration::Done);
    assert_eq!(image_files().await?, replaced);

    app.put(&path)
        .acting_as(&user)
        .json(json!({ "values": values(&item)?, "remove_image": true }))
        .await
        .assert_redirect_to("/");
    assert_eq!(items::regenerate_image(item.id).await?, Regeneration::NoImage);
    assert!(image_files().await?.is_empty());

    app.delete(&path).acting_as(&user).await.assert_redirect_to("/");
    assert_eq!(items::regenerate_image(item.id).await?, Regeneration::NoImage);
    assert!(image_files().await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_copy_gets_its_own_files_which_outlive_the_original(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    // Over the 8 MB that `storage::get` reads.
    let mut heavy = picture(800, 1200, ImageFormat::Jpeg);
    heavy.resize(9 * 1024 * 1024, 0);
    let dune = add(&app, &user, heavy.clone()).await?;

    let copy = copy_of(&app, &user, &dune, dune.id).await?;

    let (original, copied) = (image_of(&dune), image_of(&copy));
    assert_ne!(copied.id, original.id);
    assert_eq!(
        (&copied.extension, copied.width, copied.height),
        (&original.extension, original.width, original.height)
    );
    assert_eq!(values(&copy)?, values(&dune)?);
    assert_eq!(image_files().await?.len(), 10);
    let entry = last_activity().await?;
    assert_eq!(entry.event.as_deref(), Some("created"));
    assert_eq!(entry.properties["image"], json!("added"));
    let unchanged = Item::find_or_fail(dune.id).await?;
    assert_eq!(
        (image_of(&unchanged), unchanged.updated_at),
        (original, dune.updated_at)
    );

    app.delete(format!("/items/{}", dune.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/");
    assert_eq!(image_files().await?.len(), 5);
    let kept = storage::get_with_limit(&path_to(&copy, "original.jpg"), 10 * 1024 * 1024).await?;
    assert_eq!(kept, heavy);
    app.get(format!("/items/{}/images/{}/256", copy.id, copied.id))
        .acting_as(&user)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn the_image_of_someone_elses_item_is_refused_as_if_it_did_not_exist(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let dune = add(&app, &owner, picture(300, 300, ImageFormat::Png)).await?;
    // Even an administrator doesn't see it.
    let other = User::factory().admin().create().await?;
    let before = image_files().await?;
    let entries = activities().await?.len();

    let mut answers = Vec::new();
    for source in [dune.id, laravel::str::ulid()] {
        let response = app
            .post("/items")
            .acting_as(&other)
            .json(json!({ "item_type_id": dune.item_type_id, "values": values(&dune)?, "copy_image_from": source }))
            .await;
        response.assert_invalid_messages(&[("image", "errors.image_to_copy")]);
        answers.push((response.status(), response.text()));
    }

    assert_eq!(answers[0], answers[1], "the answer tells nothing");
    assert_eq!(Item::query().count().await?, 1);
    assert_eq!(image_files().await?, before);
    assert_eq!(activities().await?.len(), entries);

    Ok(())
}

#[laravel::test]
async fn a_refused_or_failed_copy_leaves_no_file(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let dune = add(&app, &user, picture(300, 300, ImageFormat::Png)).await?;
    let before = image_files().await?;

    let response = app
        .post("/items")
        .acting_as(&user)
        .json(json!({ "item_type_id": dune.item_type_id, "values": {}, "copy_image_from": dune.id }))
        .await;
    response.assert_invalid(&[format!("values.{}", dune.values.keys().next().expect("a title")).as_str()]);
    assert_eq!(image_files().await?, before);

    let failed: laravel::Result<()> = laravel::db::transaction(async |_| {
        images::apply(ImageChange::Copy(image_of(&dune).clone()), None).await?;
        assert_eq!(image_files().await?.len(), 10);

        Err(laravel::abort(500))
    })
    .await;
    assert!(failed.is_err());
    assert_files_become(&before).await
}

#[laravel::test]
async fn a_file_wins_over_the_image_to_copy(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let dune = add(&app, &user, picture(300, 300, ImageFormat::Png)).await?;

    app.post("/items")
        .acting_as(&user)
        .form([
            ("item_type_id", dune.item_type_id.to_string()),
            ("values", values(&dune)?.to_string()),
            ("copy_image_from", dune.id.to_string()),
        ])
        .attach("image", Attachment::fake_image("cover.png", 200, 100))
        .await
        .assert_redirect_to("/");

    let added = Item::query().filter(Item::id.ne(dune.id)).first_or_fail().await?;
    assert_eq!((image_of(&added).width, image_of(&added).height), (200, 100));
    assert_eq!(image_files().await?.len(), 10);

    Ok(())
}

#[laravel::test]
async fn an_image_with_lost_files_is_copied_with_those_it_has(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let dune = add(&app, &user, picture(300, 300, ImageFormat::Png)).await?;
    storage::delete(&path_to(&dune, "128.webp")).await?;

    let copy = copy_of(&app, &user, &dune, dune.id).await?;

    assert_eq!(image_files().await?.len(), 8);
    assert!(image_files().await?.contains(&path_to(&copy, "original.png")));

    Ok(())
}

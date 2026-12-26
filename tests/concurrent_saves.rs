//! Saves made at the same time, whose locks keep the links and the titles of entities, the Google client, the names of
//! views, and the Google accounts linked to users, right. The transaction that wraps any other test would hide them, so
//! each of these has a database of its own, where its writes are committed.

use std::collections::{BTreeSet, HashMap};
use std::io::Cursor;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use app::actions::google_credentials::{self, Rejected};
use app::actions::images::ImageChange;
use app::actions::isbn_table::{self, Updated};
use app::actions::items::{PropertyAction, PropertyEdit};
use app::actions::{
    activity_log, assistant_reviews, assistants, entities, entity_types, galleries, item_types, items,
    shared_properties,
};
use app::models::{
    AcceptedDeletion, Assistant, AssistantCode, Author, Entity, EntityType, EntityTypeProperty, HeaderFields, Item,
    ItemLink, ItemType, ItemTypeProperty, LinkedItemTypes, PropertyFields, PropertyKind, PropertyRules, PropertyValues,
    SavedView, SentImage, SentValues, Setting, SharedProperty, TextFormat, User,
};
use app::support::tokens;
use app::testing::{
    ASSISTANT_CALLBACK, ASSISTANT_ID, GOOGLE_TOKEN_URL, connected_assistant, google_accepts, image_files, isbn_agency,
    isbn_file, isbn_file_date, last_activity, request_change, revert_link, with_google,
};
use image::{ImageFormat, RgbImage};
use laravel::auth::social::{self, Provider};
use laravel::db;
use laravel::http::client::{self, Request};
use laravel::mail;
use laravel::model::{create, update};
use laravel::storage;
use laravel::str::Ulid;
use laravel::task::{sleep, timeout};
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use spatie_activitylog::Activity;
use tokio::join;

/// Enough for the two saves to meet in every order.
const ROUNDS: i64 = 25;

fn links() -> Application {
    app::testing::committing("links")
}

fn titles() -> Application {
    app::testing::committing("titles")
}

fn loops() -> Application {
    app::testing::committing("loops")
}

fn sort_loops() -> Application {
    app::testing::committing("sort_loops")
}

fn mutual() -> Application {
    app::testing::committing("mutual")
}

fn subtitles() -> Application {
    app::testing::committing("subtitles")
}

fn item_titles() -> Application {
    app::testing::committing("item_titles")
}

fn bulk() -> Application {
    app::testing::committing("bulk")
}

fn views() -> Application {
    app::testing::committing("views")
}

fn merged_views() -> Application {
    app::testing::committing("merged_views")
}

fn isbns() -> Application {
    app::testing::committing("isbns")
}

fn sent_images() -> Application {
    app::testing::committing("sent_images")
}

fn copies() -> Application {
    app::testing::committing("copies")
}

async fn entity_type(slug: &str) -> laravel::Result<EntityType> {
    let entity_type = create!(EntityType::factory() { slug }).await?;
    create!(entity_type.properties() {
        label: "Name",
        slug: "name",
        kind: PropertyKind::Text,
        required: false,
        position: 0,
    })
    .await?;

    Ok(entity_type)
}

async fn link(entity_type: &EntityType, linked: &EntityType) -> laravel::Result<EntityTypeProperty> {
    create!(entity_type.properties() {
        label: "Linked",
        slug: "linked",
        kind: PropertyKind::Entity,
        required: false,
        linked_entity_type_id: Some(linked.id),
        position: 1,
    })
    .await
}

/// On the heap: several at once would overflow the stack of a debug build.
async fn as_console<F: Future>(write: F) -> F::Output {
    activity_log::as_author(Author::Console, Box::pin(write)).await
}

fn header(slugs: &[&str]) -> laravel::Result<HeaderFields> {
    let title: Vec<Value> = slugs.iter().map(|slug| json!({ "property": slug })).collect();

    Ok(serde_json::from_value(
        json!({ "subtitle_position": "below", "templates": [{ "title": title }] }),
    )?)
}

async fn save_title(entity_type: &EntityType, slugs: &[&str]) -> laravel::Result<()> {
    let mut entity_type = entity_type.clone();

    as_console(entity_types::replace_header(&mut entity_type, header(slugs)?)).await
}

/// The lines of a type sorted by its link alone.
fn by_link() -> Vec<Vec<String>> {
    vec![vec!["linked".to_owned()]]
}

fn fields<const N: usize>(values: [(&EntityTypeProperty, Value); N]) -> HashMap<String, Value> {
    values
        .into_iter()
        .map(|(property, value)| (property.id.to_string(), value))
        .collect()
}

async fn add<const N: usize>(
    entity_type: &EntityType,
    values: [(&EntityTypeProperty, Value); N],
) -> laravel::Result<Entity> {
    as_console(entities::create(
        entity_type.id,
        fields(values).into(),
        ImageChange::Keep,
        None,
        true,
    ))
    .await
}

async fn edit<const N: usize>(entity: &Entity, values: [(&EntityTypeProperty, Value); N]) -> laravel::Result<()> {
    let mut entity = entity.clone();

    as_console(entities::update(
        &mut entity,
        fields(values).into(),
        ImageChange::Keep,
        true,
    ))
    .await
}

/// One of the two saves went through, and the other was refused with one of `messages`: a deadlock is no refusal.
fn assert_refused(first: laravel::Result<()>, second: laravel::Result<()>, messages: &[&str]) {
    let refusal = match (&first, &second) {
        (Ok(()), Err(refusal)) | (Err(refusal), Ok(())) => format!("{refusal:?}"),
        _ => panic!("one is refused: {first:?} {second:?}"),
    };

    assert!(
        messages.iter().any(|message| refusal.contains(message)),
        "unexpected refusal: {refusal}"
    );
}

fn portrait() -> laravel::Result<ImageChange> {
    let mut contents = Cursor::new(Vec::new());
    RgbImage::new(8, 8).write_to(&mut contents, ImageFormat::Png)?;

    Ok(ImageChange::Replace(contents.into_inner()))
}

async fn name_of(entity_type: &EntityType) -> laravel::Result<EntityTypeProperty> {
    entity_type
        .properties()
        .filter(EntityTypeProperty::slug.eq("name"))
        .first_or_fail()
        .await
}

#[laravel::test(app = links)]
async fn no_link_is_left_to_an_entity_deleted_at_the_same_time(app: Application) -> laravel::Result<()> {
    app.command("migrate:fresh --force").await.assert_successful();
    let (countries, publishers) = (entity_type("countries").await?, entity_type("publishers").await?);
    let country = link(&publishers, &countries).await?;

    for round in 0..ROUNDS {
        let deleted = add(&countries, []).await?;
        let publisher = add(&publishers, []).await?;
        let (saved, removed) = join!(edit(&publisher, [(&country, json!([deleted.id]))]), async {
            // The shorter of the two: later each time, so that it doesn't always come first.
            sleep(round.milliseconds()).await;
            as_console(entities::delete(deleted.clone())).await
        },);

        assert_refused(saved, removed, &["errors.invalid", "errors.entity_in_use"]);
        let is_linked = !Entity::find_or_fail(publisher.id).await?.values.is_empty();
        assert_eq!(is_linked, Entity::find(deleted.id).await?.is_some());
    }

    Ok(())
}

fn merges() -> Application {
    app::testing::committing("merges")
}

#[laravel::test(app = merges)]
async fn a_merge_leaves_no_link_to_the_entity_deleted_in_what_is_saved_at_the_same_time(
    app: Application,
) -> laravel::Result<()> {
    app.command("migrate:fresh --force").await.assert_successful();
    let (countries, publishers) = (entity_type("countries").await?, entity_type("publishers").await?);
    let (country, name) = (link(&publishers, &countries).await?, name_of(&countries).await?);
    save_title(&countries, &["name"]).await?;
    save_title(&publishers, &["linked"]).await?;
    let books = ItemType::factory().create().await?;
    let origin = create!(books.properties() {
        label: "Origin",
        slug: "origin",
        kind: PropertyKind::Entity,
        required: false,
        entity_type_id: Some(countries.id),
        position: 0,
    })
    .await?;
    let user = User::factory().create().await?;
    let mut saves = 0;

    for round in 0..ROUNDS {
        // Whichever has the smaller id is locked first.
        let mut pair = [
            add(&countries, [(&name, json!("Kept"))]).await?,
            add(&countries, [(&name, json!("Kept"))]).await?,
        ];
        if round % 2 == 0 {
            pair.reverse();
        }
        let [kept, deleted] = pair;
        let link_to_deleted = json!([deleted.id]);
        let values = || HashMap::from([(origin.id.to_string(), link_to_deleted.clone())]).into();
        let mut book = create!(Item::factory() {
            user_id: user.id,
            item_type_id: books.id,
            values: PropertyValues::from([(origin.id, link_to_deleted.clone())]),
        })
        .await?;
        let publisher = add(&publishers, [(&country, link_to_deleted.clone())]).await?;

        let (merged, item, added, entity) = join!(
            async {
                // Later each time, so that it falls at every step of the saves.
                sleep((round % 12).milliseconds()).await;
                as_console(entities::merge(kept.clone(), deleted.id)).await
            },
            as_console(items::update(&mut book, values(), ImageChange::Keep)),
            as_console(items::create(&user, books.id, values(), ImageChange::Keep, None)),
            edit(&publisher, [(&country, link_to_deleted.clone())]),
        );
        merged?;

        // A save that comes second is refused like any that names an entity that is gone.
        for saved in [item, added.map(|_| ()), entity] {
            match saved {
                Ok(()) => saves += 1,
                Err(refusal) => assert!(
                    format!("{refusal:?}").contains("errors.invalid"),
                    "unexpected refusal: {refusal:?}"
                ),
            }
        }
        assert!(Entity::find(deleted.id).await?.is_none());
        for item in Item::query().get().await? {
            assert_eq!(item.values[&origin.id], json!([kept.id]), "round {round}");
        }
        let publisher = Entity::find_or_fail(publisher.id).await?;
        assert_eq!(publisher.values[&country.id], json!([kept.id]), "round {round}");
        assert_eq!(publisher.title.as_deref(), Some("Kept"));
        Item::query().delete().await?;
    }
    assert!(saves > 0, "every save was refused");

    Ok(())
}

#[laravel::test(app = titles)]
async fn a_title_never_keeps_the_former_name_of_an_entity(app: Application) -> laravel::Result<()> {
    app.command("migrate:fresh --force").await.assert_successful();
    let (countries, publishers) = (entity_type("countries").await?, entity_type("publishers").await?);
    let country = link(&publishers, &countries).await?;
    let name = name_of(&countries).await?;
    save_title(&countries, &["name"]).await?;
    save_title(&publishers, &["linked"]).await?;

    for _ in 0..ROUNDS {
        let renamed = add(&countries, [(&name, json!("Before"))]).await?;
        let publisher = add(&publishers, []).await?;
        let (saved, name_saved, added) = join!(
            edit(&publisher, [(&country, json!([renamed.id]))]),
            edit(&renamed, [(&name, json!("After"))]),
            add(&publishers, [(&country, json!([renamed.id]))]),
        );
        saved?;
        name_saved?;

        for id in [publisher.id, added?.id] {
            assert_eq!(Entity::find_or_fail(id).await?.title.as_deref(), Some("After"));
        }
    }

    Ok(())
}

#[laravel::test(app = isbns)]
async fn a_title_never_keeps_the_hyphens_of_a_former_table(app: Application) -> laravel::Result<()> {
    app.command("migrate:fresh --force").await.assert_successful();
    let editions = entity_type("editions").await?;
    let mut isbn = name_of(&editions).await?;
    let rules = PropertyRules {
        format: Some(TextFormat::Isbn),
        ..PropertyRules::default()
    };
    update!(isbn { rules: Some(rules) }).await?;
    save_title(&editions, &["name"]).await?;

    for round in 0..ROUNDS {
        let (publisher_length, title) = if round % 2 == 0 {
            (3, "978-2-764-62279-7")
        } else {
            (4, "978-2-7646-2279-7")
        };
        let rules = [("0000000-9999999", publisher_length)];
        let _agency = isbn_agency(&isbn_file(&isbn_file_date(0), "978-2", &rules));

        let (updated, added) = join!(as_console(isbn_table::update()), async {
            sleep((round % 8).milliseconds()).await;
            add(&editions, [(&isbn, json!("9782764622797"))]).await
        });

        assert!(matches!(updated?, Ok(Updated::Replaced)));
        assert_eq!(Entity::find_or_fail(added?.id).await?.title.as_deref(), Some(title));
    }

    Ok(())
}

#[laravel::test(app = loops)]
async fn two_headers_saved_at_the_same_time_never_loop(app: Application) -> laravel::Result<()> {
    app.command("migrate:fresh --force").await.assert_successful();
    let (countries, cities) = (entity_type("countries").await?, entity_type("cities").await?);
    link(&countries, &cities).await?;
    link(&cities, &countries).await?;

    for _ in 0..ROUNDS {
        save_title(&countries, &["name"]).await?;
        save_title(&cities, &["name"]).await?;

        let (country, city) = join!(save_title(&countries, &["linked"]), save_title(&cities, &["linked"]),);

        assert_refused(country, city, &["errors.header_loop"]);
    }

    Ok(())
}

#[laravel::test(app = sort_loops)]
async fn two_sort_titles_saved_at_the_same_time_never_loop(app: Application) -> laravel::Result<()> {
    app.command("migrate:fresh --force").await.assert_successful();
    let (mut countries, mut cities) = (entity_type("countries").await?, entity_type("cities").await?);
    link(&countries, &cities).await?;
    link(&cities, &countries).await?;

    for _ in 0..ROUNDS {
        for entity_type in [&mut countries, &mut cities] {
            as_console(entity_types::replace_sort_title(entity_type, vec![])).await?;
        }

        let (country, city) = join!(
            as_console(entity_types::replace_sort_title(&mut countries, by_link())),
            as_console(entity_types::replace_sort_title(&mut cities, by_link())),
        );

        assert_refused(country, city, &["errors.sort_title_loop"]);
    }

    Ok(())
}

#[laravel::test(app = mutual)]
async fn entities_that_link_to_each_other_are_saved_at_the_same_time(app: Application) -> laravel::Result<()> {
    app.command("migrate:fresh --force").await.assert_successful();
    let (people, places) = (entity_type("people").await?, entity_type("places").await?);
    let (home, owner) = (link(&people, &places).await?, link(&places, &people).await?);
    // One of them can show the other in its title.
    save_title(&places, &["name"]).await?;
    save_title(&people, &["linked"]).await?;
    let person = add(&people, []).await?;
    let place = add(&places, []).await?;
    let name = name_of(&places).await?;

    for round in 0..ROUNDS {
        let named = json!(format!("Place {round}"));
        let (first, second) = join!(
            edit(&person, [(&home, json!([place.id]))]),
            edit(&place, [(&owner, json!([person.id])), (&name, named.clone())]),
        );
        first?;
        second?;

        assert_eq!(json!(Entity::find_or_fail(person.id).await?.title), named);
    }

    Ok(())
}

#[laravel::test(app = subtitles)]
async fn entities_that_show_each_other_in_their_subtitles_are_saved_at_the_same_time(
    app: Application,
) -> laravel::Result<()> {
    app.command("migrate:fresh --force").await.assert_successful();
    let (people, places) = (entity_type("people").await?, entity_type("places").await?);
    let (home, owner) = (link(&people, &places).await?, link(&places, &people).await?);
    for entity_type in [&people, &places] {
        let header = json!({
            "subtitle_position": "below",
            "templates": [{ "title": [{ "property": "name" }], "subtitle": [{ "property": "linked" }] }],
        });
        as_console(entity_types::replace_header(
            &mut entity_type.clone(),
            serde_json::from_value(header)?,
        ))
        .await?;
    }
    let (person_name, place_name) = (name_of(&people).await?, name_of(&places).await?);
    let person = add(&people, [(&person_name, json!("Person"))]).await?;
    let place = add(&places, [(&place_name, json!("Place"))]).await?;

    for round in 0..ROUNDS {
        let (person_named, place_named) = (format!("Person {round}"), format!("Place {round}"));
        let (first, second) = join!(
            edit(
                &person,
                [(&home, json!([place.id])), (&person_name, json!(person_named))]
            ),
            edit(
                &place,
                [(&owner, json!([person.id])), (&place_name, json!(place_named))]
            ),
        );
        first?;
        second?;

        for (id, shown) in [(person.id, place_named), (place.id, person_named)] {
            let entity = Entity::find_or_fail(id).await?;
            let title = entity.title.expect("a title");
            // The title, then the subtitle.
            assert_eq!(entity.sort_title, Some(format!("{title}\t{shown}")));
        }
    }

    Ok(())
}

#[laravel::test(app = item_titles)]
async fn an_item_never_keeps_the_former_name_of_an_entity(app: Application) -> laravel::Result<()> {
    app.command("migrate:fresh --force").await.assert_successful();
    let user = User::factory().create().await?;
    let authors = entity_type("authors").await?;
    let name = name_of(&authors).await?;
    save_title(&authors, &["name"]).await?;
    let mut books = ItemType::factory().create().await?;
    let author = create!(books.properties() {
        label: "Author",
        slug: "linked",
        kind: PropertyKind::Entity,
        required: false,
        entity_type_id: Some(authors.id),
        position: 0,
    })
    .await?;
    as_console(item_types::replace_header(&mut books, header(&["linked"])?)).await?;
    as_console(item_types::replace_sort_title(&mut books, by_link())).await?;
    let written = |id| HashMap::from([(author.id.to_string(), json!([id]))]);

    for _ in 0..ROUNDS {
        let renamed = add(&authors, [(&name, json!("Before"))]).await?;
        let mut item = as_console(items::create(
            &user,
            books.id,
            written(renamed.id).into(),
            ImageChange::Keep,
            None,
        ))
        .await?;
        let (added, saved, name_saved) = join!(
            as_console(items::create(
                &user,
                books.id,
                written(renamed.id).into(),
                ImageChange::Keep,
                None,
            )),
            as_console(items::update(&mut item, written(renamed.id).into(), ImageChange::Keep)),
            edit(&renamed, [(&name, json!("After"))]),
        );
        saved?;
        name_saved?;

        for id in [added?.id, item.id] {
            let item = Item::find_or_fail(id).await?;
            assert_eq!(item.title.as_deref(), Some("After"));
            assert_eq!(item.sort_title.as_deref(), Some("After\t"));
        }
    }

    Ok(())
}

#[laravel::test(app = bulk)]
async fn changes_of_several_items_never_block_each_other_nor_a_single_save(app: Application) -> laravel::Result<()> {
    app.command("migrate:fresh --force").await.assert_successful();
    let user = User::factory().create().await?;
    let authors = entity_type("authors").await?;
    let name = name_of(&authors).await?;
    save_title(&authors, &["name"]).await?;
    let author = add(&authors, [(&name, json!("Before"))]).await?;
    let mut types = Vec::new();
    for _ in 0..2 {
        let mut item_type = ItemType::factory().create().await?;
        let written_by = create!(item_type.properties() {
            label: "Author",
            slug: "linked",
            kind: PropertyKind::Entity,
            required: false,
            entity_type_id: Some(authors.id),
            position: 0,
        })
        .await?;
        as_console(item_types::replace_header(&mut item_type, header(&["linked"])?)).await?;
        as_console(item_types::replace_sort_title(&mut item_type, by_link())).await?;
        types.push((item_type, written_by));
    }
    let values = |of: usize| HashMap::from([(types[of].1.id.to_string(), json!([author.id]))]);
    let edit_many = |of: usize, ids: Vec<Ulid>, action| {
        let edit = PropertyEdit {
            property: types[of].1.id,
            action,
            values: values(of).into(),
        };
        let user = &user;
        as_console(async move { items::update_many(user, &ids.into_iter().collect(), edit).await })
    };

    for round in 0..ROUNDS {
        let mut added = Vec::new();
        // Both types, one after the other.
        for number in 0..8 {
            let of = number % 2;
            let item = items::create(&user, types[of].0.id, values(of).into(), ImageChange::Keep, None);
            added.push(as_console(item).await?);
        }
        let of_type = |of: usize| -> Vec<Ulid> { added.iter().skip(of).step_by(2).map(|item| item.id).collect() };
        let all: BTreeSet<Ulid> = added.iter().map(|item| item.id).collect();
        let mut single = added[6].clone();
        let title = format!("Round {round}");

        let (replaced, emptied, saved, renamed, deleted) = timeout(30.seconds(), async {
            join!(
                edit_many(0, of_type(0).into_iter().rev().collect(), PropertyAction::Replace),
                edit_many(0, of_type(0), PropertyAction::Empty),
                as_console(items::update(&mut single, values(0).into(), ImageChange::Keep)),
                edit(&author, [(&name, json!(title))]),
                as_console(async {
                    sleep(round.milliseconds()).await;
                    items::delete_many(&user, &all).await
                }),
            )
        })
        .await
        .expect("no change waits forever for another");
        renamed?;
        deleted?;
        // Once deleted, the items can't change any more; nothing else refuses these.
        for refused in [replaced.err(), emptied.err()].into_iter().flatten() {
            assert!(format!("{refused:?}").contains("errors.items_gone"), "{refused:?}");
        }
        if let Err(refused) = saved {
            assert!(!format!("{refused:?}").contains("deadlock"), "{refused:?}");
        }
        assert_eq!(Item::query().count().await?, 0);

        // Without the deletion, a title never keeps a former name.
        let kept = as_console(items::create(
            &user,
            types[1].0.id,
            values(1).into(),
            ImageChange::Keep,
            None,
        ))
        .await?;
        let (replaced, renamed) = join!(
            edit_many(1, vec![kept.id], PropertyAction::Replace),
            edit(&author, [(&name, json!("After"))]),
        );
        replaced?;
        renamed?;
        assert_eq!(
            Item::find_or_fail(kept.id).await?.sort_title.as_deref(),
            Some("After\t")
        );

        // Nor when the order of the types changes at the same time.
        let (mut item_type, mut authors) = (types[1].0.clone(), authors.clone());
        let lines = |slug: &str| {
            if round % 2 == 0 {
                vec![vec![slug.to_owned()]]
            } else {
                vec![]
            }
        };
        let (replaced, renamed, of_items, of_authors) = timeout(
            30.seconds(),
            Box::pin(async {
                join!(
                    edit_many(1, vec![kept.id], PropertyAction::Replace),
                    edit(&author, [(&name, json!("Last"))]),
                    as_console(item_types::replace_sort_title(&mut item_type, lines("linked"))),
                    as_console(entity_types::replace_sort_title(&mut authors, lines("name"))),
                )
            }),
        )
        .await
        .expect("no change waits forever for another");
        replaced?;
        renamed?;
        of_items?;
        of_authors?;
        assert_eq!(
            Item::find_or_fail(kept.id).await?.sort_title.as_deref(),
            Some(if round % 2 == 0 { "Last\t" } else { "Last" })
        );
        as_console(items::delete(kept)).await?;
        as_console(item_types::replace_sort_title(&mut item_type, by_link())).await?;
    }

    Ok(())
}

#[laravel::test(app = copies)]
async fn a_copy_never_lacks_the_files_of_an_image_removed_at_the_same_time(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    app.command("migrate:fresh --force").await.assert_successful();
    let (people, places) = (entity_type("people").await?, entity_type("places").await?);
    update!(EntityType::query().filter(EntityType::id.eq(people.id)) { allows_image: true }).await?;
    let (home, name) = (link(&people, &places).await?, name_of(&places).await?);
    save_title(&places, &["name"]).await?;
    save_title(&people, &["linked"]).await?;
    let place = add(&places, []).await?;
    let values = || fields([(&home, json!([place.id]))]).into();
    let mut copies = 0;

    for round in 0..ROUNDS {
        let mut person = as_console(entities::create(people.id, values(), portrait()?, None, true)).await?;
        let copy = entities::create(people.id, values(), ImageChange::Keep, Some(person.id), true);
        let (copied, removed, renamed) = join!(
            as_console(copy),
            async {
                // Later each time, so that it falls at every step of the copy.
                sleep(round.milliseconds()).await;
                as_console(entities::update(&mut person, values(), ImageChange::Remove, true)).await
            },
            // Its locks on the place, then on those whose title shows it, cross those of the two others.
            edit(&place, [(&name, json!(format!("Place {round}")))]),
        );
        removed?;
        renamed?;

        match copied {
            Ok(copy) => {
                copies += 1;
                let folder = format!("images/{}/", copy.image.expect("a copied image").id);
                let files = image_files().await?;
                assert_eq!(files.iter().filter(|file| file.starts_with(&folder)).count(), 5);
            }
            Err(refusal) => assert!(
                format!("{refusal:?}").contains("errors.image_to_copy"),
                "unexpected refusal: {refusal:?}"
            ),
        }
    }
    assert!(copies > 0, "every copy was refused");

    Ok(())
}

fn google_off() -> Application {
    app::testing::committing("google_off")
}

fn google_log() -> Application {
    app::testing::committing("google_log")
}

fn google_off_twice() -> Application {
    app::testing::committing("google_off_twice")
}

fn google_check() -> Application {
    app::testing::committing("google_check")
}

const OTHER_CLIENT: &str = "456-def.apps.googleusercontent.com";

/// The saved client ID, secret and domain.
async fn google_client() -> laravel::Result<[Option<String>; 3]> {
    let settings = Setting::current().await?;

    Ok([
        settings.google_client_id,
        settings.google_client_secret.map(|secret| secret.to_string()),
        settings.google_domain,
    ])
}

async fn wait_for(flag: &AtomicBool) -> laravel::Result<()> {
    timeout(10.seconds(), async {
        while !flag.load(Ordering::Relaxed) {
            sleep(1.milliseconds()).await;
        }
    })
    .await?;

    Ok(())
}

/// Save [`OTHER_CLIENT`] with `secret`, while `change` is committed between Google's answer and the save.
async fn configure_during(
    secret: Option<&str>,
    change: impl AsyncFnOnce() -> laravel::Result<()>,
) -> laravel::Result<Result<(), Rejected>> {
    let (is_locked, is_asked) = (AtomicBool::new(false), Arc::new(AtomicBool::new(false)));
    let asked = Arc::clone(&is_asked);
    let _google = client::fake().with(GOOGLE_TOKEN_URL, move |_: &Request| {
        asked.store(true, Ordering::Relaxed);
        client::response().status(400).json(json!({ "error": "invalid_grant" }))
    });

    let (saved, changed) = join!(
        async {
            wait_for(&is_locked).await?;
            as_console(google_credentials::configure(OTHER_CLIENT, secret, None)).await
        },
        db::transaction(async |_| {
            // The save waits for this lock: one that locked the row before asking Google would never ask.
            Setting::row().lock_for_update().first_or_fail().await?;
            is_locked.store(true, Ordering::Relaxed);
            wait_for(&is_asked).await?;

            change().await
        }),
    );
    changed?;

    saved
}

async fn replace_secret() -> laravel::Result<()> {
    update!(Setting::row() { google_client_secret: "replaced" }).await?;

    Ok(())
}

#[laravel::test(app = google_off)]
async fn turning_google_off_during_a_save_leaves_nothing_of_the_client(app: Application) -> laravel::Result<()> {
    app.command("migrate:fresh --force").await.assert_successful();
    let _google = google_accepts();

    for round in 0..ROUNDS {
        as_console(with_google(Some("example.com"))).await?;

        let (saved, turned_off) = join!(
            async {
                // A query later each time, so that it falls at every step of turning Google off.
                for _ in 0..round % 10 {
                    Setting::current().await?;
                }
                as_console(google_credentials::configure(OTHER_CLIENT, None, Some("example.com"))).await
            },
            as_console(google_credentials::forget()),
        );
        turned_off?;

        assert!(matches!(saved?, Ok(()) | Err(Rejected::MissingSecret)));
        assert_eq!(google_client().await?, [None, None, None]);
    }

    Ok(())
}

#[laravel::test(app = google_log)]
async fn turning_google_off_during_a_save_logs_the_client_it_erased(app: Application) -> laravel::Result<()> {
    app.command("migrate:fresh --force").await.assert_successful();
    let _google = google_accepts();
    let mut erased = 0;

    for round in 0..ROUNDS {
        as_console(with_google(Some("example.com"))).await?;

        let (saved, turned_off) = join!(
            as_console(google_credentials::configure(
                OTHER_CLIENT,
                Some("other"),
                Some("other.example.com")
            )),
            async {
                // A query later each time, so that it falls at every step of the save.
                for _ in 0..round % 10 {
                    Setting::current().await?;
                }
                as_console(google_credentials::forget()).await
            },
        );
        turned_off?;
        assert_eq!(saved?, Ok(()));

        // Otherwise, the client was saved after Google was turned off.
        if google_client().await? == [None, None, None] {
            erased += 1;
            assert_eq!(
                last_activity().await?.attribute_changes,
                json!({
                    "attributes": { "google_client_id": null, "google_domain": null },
                    "old": { "google_client_id": OTHER_CLIENT, "google_domain": "other.example.com" },
                }),
                "round {round}"
            );
        }
    }
    assert!(erased > 0, "Google was never turned off after the save");

    Ok(())
}

#[laravel::test(app = google_off_twice)]
async fn turning_google_off_twice_at_the_same_time_is_logged_once(app: Application) -> laravel::Result<()> {
    app.command("migrate:fresh --force").await.assert_successful();

    for round in 0..ROUNDS {
        as_console(with_google(Some("example.com"))).await?;
        let entries = Activity::query().count().await?;

        let (first, second) = join!(
            as_console(google_credentials::forget()),
            as_console(google_credentials::forget()),
        );
        first?;
        second?;

        assert_eq!(google_client().await?, [None, None, None]);
        assert_eq!(Activity::query().count().await?, entries + 1, "round {round}");
    }

    Ok(())
}

#[laravel::test(app = google_check)]
async fn only_the_client_google_checked_is_saved(app: Application) -> laravel::Result<()> {
    app.command("migrate:fresh --force").await.assert_successful();

    as_console(with_google(None)).await?;
    let erased = configure_during(None, async || as_console(google_credentials::forget()).await).await?;
    assert_eq!(erased, Err(Rejected::MissingSecret));
    assert_eq!(google_client().await?, [None, None, None]);

    as_console(with_google(None)).await?;
    let entries = Activity::query().count().await?;
    let replaced = configure_during(None, replace_secret).await?;
    assert_eq!(replaced, Err(Rejected::MissingSecret));
    let kept = ["123-abc.apps.googleusercontent.com", "replaced"].map(|value| Some(value.to_owned()));
    assert_eq!(google_client().await?[..2], kept);
    assert_eq!(
        Activity::query().count().await?,
        entries,
        "a refused save is not logged"
    );

    // The secret as it was when the save began, so that leaving it out as unchanged would keep the other one.
    as_console(with_google(None)).await?;
    let entries = Activity::query().count().await?;
    assert_eq!(configure_during(Some("secret"), replace_secret).await?, Ok(()));
    let given = [OTHER_CLIENT, "secret"].map(|value| Some(value.to_owned()));
    assert_eq!(google_client().await?[..2], given);
    assert_eq!(Activity::query().count().await?, entries + 1);

    Ok(())
}

fn google_links() -> Application {
    app::testing::committing("google_links")
}

fn google_twice() -> Application {
    app::testing::committing("google_twice")
}

#[laravel::test(app = google_links)]
async fn no_google_account_is_linked_through_an_address_undone_at_the_same_time(
    app: Application,
) -> laravel::Result<()> {
    app.command("migrate:fresh --force").await.assert_successful();
    with_google(None).await?;
    let mail = mail::fake();
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-intruder").verified_email("intruder@example.com"),
    );

    for round in 0..ROUNDS {
        let old = format!("ada{round}@example.com");
        let user = create!(User::factory() { email: &old }).await?;
        let confirm = request_change(&app, &mail, &user, "intruder@example.com").await;
        let revert = revert_link(&mail);
        app.post(&confirm).await;

        let (signed_in, reverted) = join!(
            async {
                // The shorter of the two: later each time, so that it falls at every step of the reversion.
                sleep(round.milliseconds()).await;
                app.get("/auth/google/callback").await
            },
            app.post(&revert),
        );

        reverted.assert_session_has("status", "profile.email_reverted");
        if signed_in.session("status").is_some() {
            signed_in.assert_session_has("status", "errors.google_unknown");
        } else {
            signed_in.assert_authenticated_as(&user);
        }
        let user = User::find_or_fail(user.id).await?;
        assert_eq!((user.email, user.provider_id), (old, None), "round {round}");
    }

    Ok(())
}

#[laravel::test(app = google_twice)]
async fn a_google_sign_in_sent_twice_at_the_same_time_works_twice(app: Application) -> laravel::Result<()> {
    app.command("migrate:fresh --force").await.assert_successful();
    with_google(None).await?;

    for round in 0..ROUNDS {
        let email = format!("ada{round}@example.com");
        let user = create!(User::factory() { email: &email }).await?;
        let _social = social::fake().with(
            Provider::GOOGLE,
            social::User::fake(format!("google-{round}")).verified_email(&email),
        );

        let (first, second) = join!(app.get("/auth/google/callback"), app.get("/auth/google/callback"));

        first.assert_authenticated_as(&user);
        second.assert_authenticated_as(&user);
    }

    Ok(())
}

#[laravel::test(app = views)]
async fn two_views_saved_at_the_same_time_never_have_the_same_name(app: Application) -> laravel::Result<()> {
    app.command("migrate:fresh --force").await.assert_successful();
    let user = User::factory().create().await?;
    let authors = entity_type("authors").await?;

    for round in 0..ROUNDS {
        let save = async |name: String| {
            app.post("/saved-views")
                .acting_as(&user)
                .json(json!({ "entity_type_id": authors.id, "name": name, "filters": { "name": "h" } }))
                .await
        };
        let answers = join!(save(format!("View {round}")), save(format!("VIEW {round}")));

        let mut refused = 0;
        for answer in [answers.0, answers.1] {
            if answer.status() == 422 {
                refused += 1;
                answer.assert_invalid_messages(&[("name", "errors.view_name_taken")]);
            } else {
                answer.assert_redirect();
            }
        }
        assert_eq!(refused, 1, "round {round}");
        assert_eq!(SavedView::query().count().await?, round.unsigned_abs() + 1);
    }

    Ok(())
}

#[laravel::test(app = merged_views)]
async fn a_view_saved_during_a_merge_never_keeps_the_entity_deleted(app: Application) -> laravel::Result<()> {
    app.command("migrate:fresh --force").await.assert_successful();
    let user = User::factory().create().await?;
    let countries = entity_type("countries").await?;
    let publishers = entity_type("publishers").await?;
    let country = link(&publishers, &countries).await?;
    let entity = async |title: &str| create!(Entity::factory() { entity_type_id: countries.id, title }).await;
    let kept = entity("Kept").await?;

    for round in 0..ROUNDS {
        let deleted = entity("Deleted").await?;
        let (saved, merged) = join!(
            async {
                app.post("/saved-views")
                    .acting_as(&user)
                    .json(json!({
                        "entity_type_id": publishers.id,
                        "name": format!("View {round}"),
                        "filters": { "linked": deleted.id },
                    }))
                    .await
            },
            async {
                // Either can come first.
                sleep((round % 5 * 2).milliseconds()).await;
                as_console(entities::merge(kept.clone(), deleted.id)).await
            },
        );
        merged?;

        if saved.status() == 422 {
            saved.assert_invalid_messages(&[("filters", "errors.view_without_filter")]);
        } else {
            saved.assert_redirect();
        }
        for view in SavedView::query().get().await? {
            assert_eq!(view.filters[&country.id], json!(kept.id), "round {round}");
        }
    }
    assert!(SavedView::query().count().await? > 0, "every view was refused");

    Ok(())
}

/// The folders of the images on the disk, and those that an item has or that still wait for one: always the same.
async fn image_folders() -> laravel::Result<(BTreeSet<String>, BTreeSet<String>)> {
    let on_disk = image_files()
        .await?
        .iter()
        .filter_map(|file| Some(file.split('/').nth(1)?.to_owned()))
        .collect();
    let mut known: BTreeSet<String> = Item::query()
        .get()
        .await?
        .iter()
        .flat_map(|item| item.images().map(|image| image.id.to_string()).collect::<Vec<_>>())
        .collect();
    known.extend(SentImage::query().get().await?.iter().map(|sent| sent.id.to_string()));

    Ok((on_disk, known))
}

#[laravel::test(app = sent_images)]
async fn an_image_sent_goes_to_a_single_gallery_and_none_loses_nor_leaves_its_files(
    app: Application,
) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    app.command("migrate:fresh --force").await.assert_successful();
    let user = User::factory().create().await?;
    let mut contents = Cursor::new(Vec::new());
    RgbImage::new(8, 8).write_to(&mut contents, ImageFormat::Png)?;
    let contents = contents.into_inner();

    for round in 0..ROUNDS {
        let keeps_gallery = round % 2 == 0;
        let mut item_type = ItemType::factory().create().await?;
        let photos = create!(item_type.properties() {
            label: "Photos",
            slug: "photos",
            kind: PropertyKind::Gallery,
            required: false,
            position: 0,
        })
        .await?;
        let title: PropertyFields =
            serde_json::from_value(json!({ "label": "Title", "slug": "title", "kind": "text" }))?;
        let with = |ids: Vec<Ulid>| SentValues::from(HashMap::from([(photos.id.to_string(), json!(ids))])).by(&user);
        let send = async || Ok::<_, laravel::Error>(galleries::send(&user, contents.clone()).await?.id);
        let (first, second, third) = (send().await?, send().await?, send().await?);
        let item = as_console(items::create(
            &user,
            item_type.id,
            with(vec![first]),
            ImageChange::Keep,
            None,
        ))
        .await?;
        // Old enough to be deleted at any time.
        update!(SentImage::query().filter(SentImage::id.eq(third)) { created_at: laravel::now() - 2.days() }).await?;

        let (mut edited, mut edited_too) = (item.clone(), item.clone());
        let accepted: Vec<AcceptedDeletion> = serde_json::from_value(json!([{ "property": photos.id, "count": 9 }]))?;
        let (one, other, created, pruned, deleted) = timeout(
            30.seconds(),
            Box::pin(async {
                join!(
                    as_console(items::update(&mut edited, with(vec![second, first]), ImageChange::Keep)),
                    as_console(items::update(
                        &mut edited_too,
                        with(vec![third, second]),
                        ImageChange::Keep
                    )),
                    as_console(items::create(
                        &user,
                        item_type.id,
                        with(vec![third, second]),
                        ImageChange::Keep,
                        None
                    )),
                    galleries::prune(),
                    as_console(async {
                        if keeps_gallery {
                            return Ok(());
                        }
                        // Later each time, so that it falls at every step of the saves.
                        sleep((round * 2).milliseconds()).await;
                        item_types::replace_properties(&mut item_type, vec![title].into(), &[], &accepted).await
                    }),
                )
            }),
        )
        .await
        .expect("no change waits forever for another");
        pruned?;
        deleted?;
        for refused in [one.err(), other.err(), created.err()].into_iter().flatten() {
            let refused = format!("{refused:?}");
            assert!(
                refused.contains("errors.image_gone") || refused.contains("errors.invalid"),
                "{refused}"
            );
        }

        let (on_disk, known) = image_folders().await?;
        assert_eq!(on_disk, known);
        let mut saved: Vec<Ulid> = Item::query()
            .get()
            .await?
            .iter()
            .flat_map(|item| item.images().map(|image| image.id).collect::<Vec<_>>())
            .collect();
        assert_eq!(saved.is_empty(), !keeps_gallery);
        let count = saved.len();
        saved.sort();
        saved.dedup();
        assert_eq!(saved.len(), count, "no image is in two galleries");
        as_console(item_types::delete(item_type)).await?;
        SentImage::query().delete().await?;
        app::actions::images::delete_all().await?;
    }

    Ok(())
}

fn item_links() -> Application {
    app::testing::committing("item_links")
}

/// Books and films that share a two-way property, with the same label on both sides, and an item of each.
async fn linked_types() -> laravel::Result<(User, [ItemType; 2], SharedProperty)> {
    let user = User::factory().create().await?;
    let shared = create!(SharedProperty {
        label: "Goes with",
        slug: "goes-with",
        kind: PropertyKind::Item,
        multiple: true,
        linked_item_types: Some(LinkedItemTypes::ALL),
        two_way: true,
    })
    .await?;
    let mut types = Vec::new();
    for slug in ["books", "films"] {
        let item_type = create!(ItemType::factory() { slug }).await?;
        create!(item_type.properties() {
            shared_property_id: Some(shared.id),
            label: "Goes with",
            slug: "goes-with",
            kind: PropertyKind::Item,
            required: false,
            multiple: true,
            linked_item_types: Some(LinkedItemTypes::ALL),
            two_way: true,
            position: 0,
        })
        .await?;
        types.push(item_type);
    }

    Ok((user, types.try_into().expect("two types"), shared))
}

/// Save an item as its form does, linked to `others`.
async fn save_links<const N: usize>(item: &Item, others: [&Item; N]) -> laravel::Result<()> {
    let property = ItemTypeProperty::query()
        .filter(ItemTypeProperty::item_type_id.eq(item.item_type_id))
        .first_or_fail()
        .await?;
    let ids: Vec<Ulid> = others.into_iter().map(|other| other.id).collect();
    let values = SentValues::from(HashMap::from([(property.id.to_string(), json!(ids))]));

    as_console(items::update(&mut item.clone(), values, ImageChange::Keep)).await
}

/// The items that each of `items` shows as linked, in the order of their ids.
async fn shown_links(items: &[&Item]) -> laravel::Result<Vec<BTreeSet<Ulid>>> {
    let ids: Vec<Ulid> = items.iter().map(|item| item.id).collect();
    let links = ItemLink::of(&ids).await?;

    Ok(ids
        .iter()
        .map(|id| {
            links
                .get(id)
                .into_iter()
                .flat_map(|links| links.values().flatten().copied())
                .collect()
        })
        .collect())
}

#[laravel::test(app = item_links)]
async fn both_sides_of_the_links_saved_at_the_same_time_agree(app: Application) -> laravel::Result<()> {
    app.command("migrate:fresh --force").await.assert_successful();
    let (user, [books, films], shared) = linked_types().await?;
    let add = async |item_type: &ItemType| {
        create!(Item::factory() {
            user_id: user.id,
            item_type_id: item_type.id,
        })
        .await
    };

    for round in 0..ROUNDS {
        let [first, second, third] = [add(&books).await?, add(&films).await?, add(&books).await?];
        // Each names the others, in every order, while one is deleted, the types are changed, and an entity type is.
        let deleted = [add(&films).await?, add(&books).await?];
        save_links(&deleted[0], [&deleted[1], &first]).await?;
        let (mut sorted, mut renamed) = (books.clone(), shared.clone());
        let (selected, order) = (BTreeSet::from([deleted[1].id]), [films.id, books.id]);
        let title = vec![vec!["goes-with".to_owned()]];
        let own = books.properties().first_or_fail().await?;
        let copied = SentValues::from(HashMap::from([(own.id.to_string(), json!([third.id, first.id]))]));
        let (one, two, three, copy, gone, selection, reordered, refused, changed) = join!(
            save_links(&first, [&second, &third]),
            save_links(&second, [&third, &first]),
            save_links(&third, [&first]),
            as_console(items::create(
                &user,
                books.id,
                copied.copied_from(Some(third.id)),
                ImageChange::Keep,
                None,
            )),
            async {
                sleep((round % 5).milliseconds()).await;
                as_console(items::delete(deleted[0].clone())).await
            },
            as_console(items::delete_many(&user, &selected)),
            as_console(item_types::reorder(&order)),
            as_console(item_types::replace_sort_title(&mut sorted, title)),
            as_console(shared_properties::update(
                &mut renamed,
                serde_json::from_value(json!({
                    "label": format!("Goes with {round}"), "slug": "goes-with", "kind": "item",
                    "linked_item_types": "all", "two_way": true,
                }))?,
                0,
            )),
        );
        // A deadlock would be an error of the database.
        for done in [one, two, three, gone, selection, reordered, changed] {
            done?;
        }
        // The property can't be in a sort title, whoever comes first.
        assert_refused(refused, Ok(()), &["errors.invalid"]);

        let copy = copy?;
        let items = [&first, &second, &third, &copy];
        let shown = shown_links(&items).await?;
        for (item, linked) in items.iter().zip(&shown) {
            for (other, back) in items.iter().zip(&shown) {
                assert_eq!(linked.contains(&other.id), back.contains(&item.id));
            }
            assert!(linked.iter().all(|id| items.iter().any(|item| item.id == *id)));
        }
        // Each pair once, whoever linked them.
        let rows = ItemLink::query().filter(ItemLink::item_id.is_in(items.map(|item| item.id)));
        let pairs: usize = shown.iter().map(BTreeSet::len).sum();
        assert_eq!(rows.count().await?, pairs as u64 / 2);
    }

    Ok(())
}

fn reviewed_links() -> Application {
    app::testing::committing("reviewed_links")
}

#[laravel::test(app = reviewed_links)]
async fn an_assistant_edits_linked_items_while_they_are_saved(app: Application) -> laravel::Result<()> {
    app.command("migrate:fresh --force").await.assert_successful();
    let (user, [books, films], _) = linked_types().await?;
    let (assistant, _) = connected_assistant(&user, true).await?;
    entity_type("authors").await?;
    let year = create!(books.properties() {
        label: "Year",
        slug: "year",
        kind: PropertyKind::Number,
        required: false,
        position: 1,
    })
    .await?;
    let mut items = Vec::new();
    for item_type in [&books, &films, &books, &films] {
        items.push(
            create!(Item::factory() {
                user_id: user.id,
                item_type_id: item_type.id,
            })
            .await?,
        );
    }
    let [first, second, third, fourth] = [&items[0], &items[1], &items[2], &items[3]];
    save_links(first, [second, fourth]).await?;
    save_links(third, [second, fourth]).await?;

    for round in 0..ROUNDS {
        let change = |year: i64| -> laravel::Result<assistant_reviews::Changes<assistant_reviews::SentImage>> {
            Ok(serde_json::from_value(json!({
                // It locks the entity types, which a save shares.
                "entities": [{ "type": "authors", "values": {} }],
                "edits": [
                    { "id": third.id, "values": { "year": year } },
                    { "id": first.id, "values": { "year": year } },
                ],
            }))?)
        };
        let bulk = PropertyEdit {
            property: year.id,
            action: PropertyAction::Replace,
            values: SentValues::from(HashMap::from([(year.id.to_string(), json!(round))])),
        };
        let selected = BTreeSet::from([first.id, third.id]);
        let (reviewed, one, two, several) = join!(
            as_console(async {
                sleep((round % 5).milliseconds()).await;
                let prepared = assistant_reviews::prepare(&user, &assistant, change(1000 + round)?).await?;
                match assistant_reviews::confirm(&user, &assistant, prepared.id).await {
                    // The bulk edit changed one of its items since.
                    Err(error) if error.to_string().contains("changed since") => Ok(()),
                    confirmed => confirmed.map(|_| ()),
                }
            }),
            save_links(second, [first, third]),
            save_links(fourth, [third, first]),
            as_console(items::update_many(&user, &selected, bulk)),
        );
        // A deadlock would be an error of the database.
        for done in [reviewed, one, two, several] {
            done?;
        }
    }

    Ok(())
}

fn linked_type_deleted() -> Application {
    app::testing::committing("linked_type_deleted")
}

#[laravel::test(app = linked_type_deleted)]
async fn a_type_deleted_while_items_link_to_its_own_leaves_no_link(app: Application) -> laravel::Result<()> {
    app.command("migrate:fresh --force").await.assert_successful();

    for round in 0..ROUNDS {
        let (user, [books, films], shared) = linked_types().await?;
        let add = async |item_type: &ItemType| {
            create!(Item::factory() {
                user_id: user.id,
                item_type_id: item_type.id,
            })
            .await
        };
        let (book, film) = (add(&books).await?, add(&films).await?);
        let names = json!([{ "label": "Film", "slug": "film", "kind": "item", "linked_item_types": [films.id] }]);
        let mut fields: Vec<PropertyFields> = serde_json::from_value(names)?;
        let own = books.properties().first_or_fail().await?;
        fields.push(serde_json::from_value(
            json!({ "id": own.id, "shared_property_id": shared.id }),
        )?);

        let mut naming = books.clone();
        let (saved, deleted, named) = join!(
            save_links(&book, [&film]),
            async {
                sleep((round % 6).milliseconds()).await;
                as_console(item_types::delete(films.clone())).await
            },
            as_console(item_types::replace_properties(&mut naming, fields.into(), &[], &[])),
        );
        if let Err(error) = saved {
            assert_refused(Err(error), Ok(()), &["errors.invalid"]);
        }
        // Either the type goes first, and can't be named, or the property names it alone, and it stays.
        let is_gone = deleted.is_ok();
        assert_refused(deleted, named, &["errors.item_type_in_use", "errors.invalid"]);
        assert_eq!(ItemType::find(films.id).await?.is_none(), is_gone);
        let links = shown_links(&[&book]).await?;
        assert_eq!(links[0].is_empty(), is_gone || ItemLink::query().count().await? == 0);

        for left in ItemType::query().get().await? {
            left.delete().await?;
        }
        shared.delete().await?;
    }

    Ok(())
}

fn connections() -> Application {
    app::testing::committing("connections")
}

#[laravel::test(app = connections)]
async fn no_assistant_stays_connected_when_the_email_changes_at_the_same_time(app: Application) -> laravel::Result<()> {
    app.command("migrate:fresh --force").await.assert_successful();
    let mail = mail::fake();

    for round in 0..ROUNDS {
        let user = User::factory().create().await?;
        let code = format!("code {round}");
        create!(AssistantCode {
            user_id: user.id,
            hashed_code: tokens::hashed(&code),
            client_id: ASSISTANT_ID,
            client_name: "Claude",
            redirect_uri: ASSISTANT_CALLBACK,
            code_challenge: tokens::hashed("verifier"),
            resource: "https://omnia.test/mcp",
            can_write: true,
            expires_at: laravel::now().plus(10.minutes()),
        })
        .await?;
        let confirm = request_change(&app, &mail, &user, &format!("new{round}@example.com")).await;

        let (connected, confirmed) = join!(
            async {
                // Later each time, so that it falls at every step of the change.
                sleep(round.milliseconds()).await;
                assistants::connect(assistants::Exchange {
                    code: &code,
                    client_id: ASSISTANT_ID,
                    redirect_uri: ASSISTANT_CALLBACK,
                    code_verifier: "verifier",
                })
                .await
            },
            app.post(&confirm),
        );

        connected?.ok();
        confirmed.assert_redirect();
        assert_eq!(Assistant::query().count().await?, 0, "round {round}");
        assert_eq!(AssistantCode::query().count().await?, 0, "round {round}");
    }

    Ok(())
}

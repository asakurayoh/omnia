use app::actions::activity_log::{self, Entry};
use app::models::{
    Author, Entity, EntityType, EntityTypeProperty, Item, ItemType, ItemTypeProperty, LogName, PropertyKind, User,
};
use app::testing::activities;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// A book of the user, with its title, added and then renamed on the page.
async fn renamed_book(app: &Application, user: &User) -> laravel::Result<(Item, ItemTypeProperty)> {
    let books = ItemType::factory().create().await?;
    let title = create!(books.properties() {
        label: "Title",
        slug: "title",
        kind: PropertyKind::Text,
        required: true,
        position: 0,
    })
    .await?;
    let values = |text: &str| json!({ title.id.to_string(): text });

    app.post("/items")
        .acting_as(user)
        .json(json!({ "item_type_id": books.id, "values": values("Dune") }))
        .await
        .assert_redirect_to("/");
    let book = Item::query().first_or_fail().await?;
    app.put(format!("/items/{}", book.id))
        .acting_as(user)
        .json(json!({ "values": values("Dune Messiah") }))
        .await
        .assert_redirect_to("/");

    Ok((book, title))
}

/// An author added by `user` on the page.
async fn added_author(app: &Application, user: &User) -> laravel::Result<(Entity, EntityTypeProperty)> {
    let authors = EntityType::factory().create().await?;
    let name = create!(authors.properties() {
        label: "Name",
        slug: "name",
        kind: PropertyKind::Text,
        required: true,
        position: 0,
    })
    .await?;

    app.post("/entities")
        .acting_as(user)
        .json(json!({ "entity_type_id": authors.id, "values": { name.id.to_string(): "Frank Herbert" } }))
        .await;

    Ok((Entity::query().first_or_fail().await?, name))
}

/// What the log could hold about anyone, in an entry about `author`.
async fn record_private_data(author: &Entity, user: &User) -> laravel::Result<()> {
    Entry::new(LogName::Entities, "updated")
        .by(user)
        .about(author)
        .with(json!({
            "ip": "203.0.113.7",
            "email": user.email,
            "old_email": "old@example.com",
            "new_email": "new@example.com",
            "image": "added",
        }))
        .record()
        .await
}

#[laravel::test]
async fn the_owner_of_an_item_reads_its_changes_newest_first(app: Application) -> laravel::Result<()> {
    let owner = User::factory().admin().create().await?;
    let (book, title) = renamed_book(&app, &owner).await?;
    let id = title.id.to_string();

    let history: Value = app
        .get(format!("/items/{}/history", book.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .json();

    let entries = history["entries"].as_array().expect("the entries");
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0]["event"], "updated");
    assert_eq!(
        entries[0]["changes"],
        json!({
            "old": { "values": { &id: "Dune" } },
            "attributes": { "values": { &id: "Dune Messiah" } },
        })
    );
    assert_eq!(entries[1]["event"], "created");
    assert_eq!(entries[1]["subject_type"], "item");
    assert_eq!(entries[1]["changes"]["attributes"]["values"], json!({ &id: "Dune" }));
    assert_eq!(entries[1]["properties"], json!({ "labels": { &id: "Title" } }));
    assert_eq!(history["next"], Value::Null);
    for entry in entries {
        assert!(entry.get("author").is_none(), "even for those who can view the log");
    }

    Ok(())
}

#[laravel::test]
async fn the_history_of_someone_elses_item_answers_as_if_it_did_not_exist(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;
    let (book, _) = renamed_book(&app, &owner).await?;
    let path = format!("/items/{}/history", book.id);

    let refused = app
        .get(&path)
        .header("Accept", "application/json")
        .acting_as(&admin)
        .await
        .assert_not_found()
        .text();
    app.delete(format!("/items/{}", book.id))
        .acting_as(&owner)
        .await
        .assert_redirect_to("/");
    let missing = app
        .get(&path)
        .header("Accept", "application/json")
        .acting_as(&admin)
        .await
        .assert_not_found()
        .text();
    assert_eq!(refused, missing);

    Ok(())
}

#[laravel::test]
async fn signed_out_visitors_read_no_history(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let book = create!(Item::factory() { user_id: user.id }).await?;
    let author = Entity::factory().create().await?;

    app.get(format!("/items/{}/history", book.id))
        .await
        .assert_redirect_to("/login");
    app.get(format!("/entities/{}/history", author.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn every_user_reads_the_history_of_an_entity_without_its_authors(app: Application) -> laravel::Result<()> {
    let camille = create!(User::factory() { name: "Camille Roy", email: "camille@example.com" }).await?;
    let reader = User::factory().create().await?;
    let (author, name) = added_author(&app, &camille).await?;
    record_private_data(&author, &camille).await?;

    let body = app
        .get(format!("/entities/{}/history", author.id))
        .acting_as(&reader)
        .await
        .assert_ok()
        .text();
    let history: Value = serde_json::from_str(&body)?;

    assert_eq!(history["entries"][0]["properties"], json!({ "image": "added" }));
    assert_eq!(
        history["entries"][1]["changes"]["attributes"]["values"],
        json!({ name.id.to_string(): "Frank Herbert" })
    );
    for entry in history["entries"].as_array().expect("the entries") {
        let mut keys: Vec<_> = entry.as_object().expect("an entry").keys().collect();
        keys.sort();
        assert_eq!(
            keys,
            ["changes", "created_at", "event", "id", "properties", "subject_type"]
        );
    }
    for private in ["Camille", "causer", "author", "203.0.113.7", "example.com"] {
        assert!(!body.contains(private), "{private} is in {body}");
    }

    Ok(())
}

#[laravel::test]
async fn those_who_view_the_log_read_the_authors_of_an_entitys_changes(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let camille = create!(User::factory() { name: "Camille Roy", email: "camille@example.com" }).await?;
    let gone = User::factory().create().await?;
    let (author, _) = added_author(&app, &camille).await?;
    record_private_data(&author, &camille).await?;
    record_private_data(&author, &gone).await?;
    gone.clone().delete().await?;
    activity_log::as_author(
        Author::Console,
        Entry::new(LogName::Entities, "updated").about(&author).record(),
    )
    .await?;

    let body = app
        .get(format!("/entities/{}/history", author.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .text();
    let history: Value = serde_json::from_str(&body)?;

    let authors: Vec<_> = history["entries"]
        .as_array()
        .expect("the entries")
        .iter()
        .map(|entry| entry["author"].clone())
        .collect();
    let by_camille = json!({ "causer_type": "user", "causer_id": camille.id.to_string(), "name": "Camille Roy" });
    assert_eq!(
        authors,
        [
            json!({ "causer_type": "console", "causer_id": "console", "name": null }),
            json!({ "causer_type": "user", "causer_id": gone.id.to_string(), "name": null }),
            by_camille.clone(),
            by_camille,
        ]
    );
    for private in ["203.0.113.7", "example.com"] {
        assert!(!body.contains(private), "{private} is in {body}");
    }

    Ok(())
}

#[laravel::test]
async fn a_history_has_only_the_changes_of_its_own_subject(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let book = create!(Item::factory() { user_id: user.id }).await?;
    let other = create!(Item::factory() { user_id: user.id }).await?;
    activity_log::clear().await?;
    Entry::new(LogName::Items, "updated").about(&other).record().await?;

    app.get(format!("/items/{}/history", book.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("entries", json!([]))
        .assert_json_path("next", Value::Null);

    Ok(())
}

#[laravel::test]
async fn a_long_history_comes_a_page_at_a_time(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let book = create!(Item::factory() { user_id: user.id }).await?;
    activity_log::clear().await?;
    for _ in 0..31 {
        Entry::new(LogName::Items, "updated").about(&book).record().await?;
    }
    let oldest = activities().await?[0].id;
    let path = format!("/items/{}/history", book.id);

    let newest: Value = app.get(&path).acting_as(&user).await.assert_ok().json();
    let next = newest["next"].as_str().expect("another page");
    // A change made in the meantime doesn't move the older ones.
    Entry::new(LogName::Items, "updated").about(&book).record().await?;
    let older: Value = app
        .get(format!("{path}?cursor={next}"))
        .acting_as(&user)
        .await
        .assert_ok()
        .json();

    let ids = |page: &Value| -> Vec<i64> {
        page["entries"]
            .as_array()
            .expect("the entries")
            .iter()
            .filter_map(|entry| entry["id"].as_i64())
            .collect()
    };
    assert_eq!(ids(&newest).len(), 30);
    assert_eq!(ids(&older), [oldest]);
    assert_eq!(older["next"], Value::Null);

    Ok(())
}

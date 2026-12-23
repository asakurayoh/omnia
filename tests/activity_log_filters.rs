//! The filters of the activity log's page by type, by action and by day. `activity_log.rs` has those by log and author.

use std::collections::BTreeMap;

use app::actions::activity_log::Entry;
use app::models::{Entity, EntityType, ItemType, LogName, PropertyKind, SharedProperty, User};
use app::testing::activities;
use laravel::model::create;
use laravel::str::Ulid;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use spatie_activitylog::ActivityLog;

async fn page(app: &Application, admin: &User, query: &str) -> TestResponse {
    app.get(format!("/activity-log?{query}")).acting_as(admin).await
}

/// What the page lists for this `query`, oldest first: the event of each entry and what it's about.
async fn listed(app: &Application, admin: &User, query: &str) -> Vec<(String, String)> {
    let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
    let mut listed = Vec::new();
    page(app, admin, query)
        .await
        .assert_inertia()
        .satisfies("entries.data", |entries: Vec<Value>| {
            listed.extend(entries.iter().rev().map(|entry| {
                let properties = &entry["properties"];
                let subject = properties.get("title").or_else(|| properties.get("name"));

                (text(&entry["event"]), subject.map(text).unwrap_or_default())
            }));
            true
        });

    listed
}

fn entries(expected: &[(&str, &str)]) -> Vec<(String, String)> {
    expected
        .iter()
        .map(|(event, subject)| ((*event).to_owned(), (*subject).to_owned()))
        .collect()
}

/// An entry about `name`, recorded at this moment.
async fn recorded_at(name: &str, moment: &str) -> laravel::Result<()> {
    ActivityLog::default()
        .activity()
        .in_log(LogName::Items.as_str())
        .event("updated")
        .with_property("name", name)
        .created_at(moment.parse()?)
        .log("updated")
        .await?;

    Ok(())
}

async fn item_type(plural: &str) -> laravel::Result<ItemType> {
    let item_type = create!(ItemType::factory() {
        singular: plural.trim_end_matches('s'),
        plural,
        slug: plural.to_lowercase(),
    })
    .await?;
    create!(item_type.properties() {
        label: "Title",
        slug: "title",
        kind: PropertyKind::Text,
        required: false,
        position: 0,
    })
    .await?;

    Ok(item_type)
}

async fn entity_type(plural: &str) -> laravel::Result<EntityType> {
    create!(EntityType::factory() {
        singular: plural.trim_end_matches('s'),
        plural,
        slug: plural.to_lowercase(),
    })
    .await
}

/// Books, whose Author links to Authors, whose Country links to Countries, with one record of each; and Films. Books
/// also use the shared property Year.
async fn library(app: &Application, admin: &User) -> laravel::Result<(ItemType, EntityType, EntityType)> {
    let countries = entity_type("Countries").await?;
    let authors = entity_type("Authors").await?;
    let country = create!(authors.properties() {
        label: "Country",
        slug: "country",
        kind: PropertyKind::Entity,
        required: false,
        linked_entity_type_id: Some(countries.id),
        multiple: false,
        position: 0,
    })
    .await?;
    let books = item_type("Books").await?;
    let author = create!(books.properties() {
        label: "Author",
        slug: "author",
        kind: PropertyKind::Entity,
        required: false,
        entity_type_id: Some(authors.id),
        multiple: false,
        position: 1,
    })
    .await?;
    let shared = create!(SharedProperty {
        label: "Year",
        slug: "year",
        kind: PropertyKind::Number,
    })
    .await?;
    create!(books.properties() {
        label: "Year",
        slug: "year",
        kind: PropertyKind::Number,
        required: false,
        shared_property_id: Some(shared.id),
        position: 2,
    })
    .await?;
    let films = item_type("Films").await?;

    let us = add_entity(app, admin, &countries, json!({})).await?;
    let herbert = add_entity(app, admin, &authors, json!({ country.id.to_string(): [us] })).await?;
    for (item_type, values) in [
        (&books, json!({ author.id.to_string(): [herbert] })),
        (&films, json!({})),
    ] {
        app.post("/items")
            .acting_as(admin)
            .json(json!({ "item_type_id": item_type.id, "values": values }))
            .await
            .assert_redirect();
    }

    Ok((books, authors, countries))
}

async fn add_entity(app: &Application, admin: &User, entity_type: &EntityType, values: Value) -> laravel::Result<Ulid> {
    app.post("/entities")
        .acting_as(admin)
        .json(json!({ "entity_type_id": entity_type.id, "values": values }))
        .await
        .assert_ok();

    Ok(Entity::query()
        .filter(Entity::entity_type_id.eq(entity_type.id))
        .first_or_fail()
        .await?
        .id)
}

#[laravel::test]
async fn an_item_type_lists_its_items_itself_and_its_properties(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (books, ..) = library(&app, &admin).await?;

    assert_eq!(
        listed(&app, &admin, &format!("type={}", books.id)).await,
        entries(&[
            ("created", "Books"),
            ("created", "Title"),
            ("created", "Author"),
            ("shared_property_added", "Year"),
            ("created", ""),
        ])
    );

    Ok(())
}

#[laravel::test]
async fn an_entity_type_lists_neither_what_links_to_it_nor_its_property(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (_, authors, countries) = library(&app, &admin).await?;

    assert_eq!(
        listed(&app, &admin, &format!("type={}", authors.id)).await,
        entries(&[("created", "Authors"), ("created", "Country"), ("created", "")])
    );
    assert_eq!(
        listed(&app, &admin, &format!("type={}", countries.id)).await,
        entries(&[("created", "Countries"), ("created", "")])
    );

    Ok(())
}

#[laravel::test]
async fn an_unknown_type_is_ignored_and_the_links_keep_a_known_one(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let books = item_type("Books").await?;
    let all = activities().await?.len();

    for unknown in ["01kd3v7m2q8xw5t9rbn4hcz6ej", "nonsense"] {
        page(&app, &admin, &format!("type={unknown}"))
            .await
            .assert_inertia()
            .has_count("entries.data", all)
            .equals("filters.type", json!(null));
    }
    page(&app, &admin, &format!("type={}", books.id))
        .await
        .assert_inertia()
        .equals("filters.type", books.id.to_string())
        .satisfies("entries.first_page_url", |url: String| {
            url.contains(&format!("type={}", books.id))
        });

    Ok(())
}

#[laravel::test]
async fn every_event_is_under_the_action_of_its_icon(app: Application) -> laravel::Result<()> {
    let actions: BTreeMap<String, String> =
        serde_json::from_str(include_str!("fixtures/activity-actions.json")).expect("the actions");
    let admin = User::factory().admin().create().await?;
    for event in actions.keys() {
        Entry::new(LogName::Security, event).record().await?;
    }
    ActivityLog::default()
        .activity()
        .in_log("security")
        .log("no event")
        .await?;

    for action in ["added", "edited", "deleted", "other"] {
        let mut expected: Vec<&str> = actions
            .iter()
            .filter(|(_, of_event)| *of_event == action)
            .map(|(event, _)| event.as_str())
            .collect();
        if action == "other" {
            expected.push("");
        }
        let listed = listed(&app, &admin, &format!("log=security&action={action}")).await;
        let events: Vec<&str> = listed.iter().map(|(event, _)| event.as_str()).collect();

        assert_eq!(events, expected, "{action}");
    }

    Ok(())
}

#[laravel::test]
async fn an_unknown_action_is_ignored_and_the_links_keep_a_known_one(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    Entry::new(LogName::Settings, "updated").record().await?;

    page(&app, &admin, "action=nonsense")
        .await
        .assert_inertia()
        .has_count("entries.data", 2)
        .equals("filters.action", json!(null));
    page(&app, &admin, "action=edited")
        .await
        .assert_inertia()
        .has_count("entries.data", 1)
        .equals("filters.action", "edited")
        .satisfies("entries.first_page_url", |url: String| url.contains("action=edited"));

    Ok(())
}

#[laravel::test]
async fn a_day_is_the_one_of_the_time_zone_and_both_limits_are_included(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    // In Toronto, five hours behind UTC, all but the first and the last are on December 17, 18 and 19.
    for (name, moment) in [
        ("16, last second", "2026-12-17T04:59:59Z"),
        ("17, midnight", "2026-12-17T05:00:00Z"),
        ("18, midnight", "2026-12-18T05:00:00Z"),
        ("18, late", "2026-12-19T04:59:59.999Z"),
        ("19, midnight", "2026-12-19T05:00:00Z"),
        ("20, midnight", "2026-12-20T05:00:00Z"),
    ] {
        recorded_at(name, moment).await?;
    }
    let days = async |query: &str| -> Vec<String> {
        let listed = listed(&app, &admin, &format!("log=items&{query}")).await;

        listed.into_iter().map(|(_, name)| name).collect()
    };
    let toronto = "tz=America/Toronto";

    assert_eq!(
        days(&format!("date=2026-12-18&{toronto}")).await,
        ["18, midnight", "18, late"]
    );
    assert_eq!(
        days(&format!("from=2026-12-17&to=2026-12-18&{toronto}")).await,
        ["17, midnight", "18, midnight", "18, late"]
    );
    assert_eq!(
        days(&format!("from=2026-12-19&{toronto}")).await,
        ["19, midnight", "20, midnight"]
    );
    assert_eq!(
        days(&format!("to=2026-12-17&{toronto}")).await,
        ["16, last second", "17, midnight"]
    );
    assert!(
        days(&format!("from=2026-12-19&to=2026-12-17&{toronto}"))
            .await
            .is_empty()
    );
    for utc in ["", "&tz=UTC", "&tz=Mars/Olympus"] {
        assert_eq!(days(&format!("date=2026-12-18{utc}")).await, ["18, midnight"], "{utc}");
    }

    Ok(())
}

#[laravel::test]
async fn a_day_when_the_clocks_change_is_complete(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    // In Toronto, March 8, 2026 has 23 hours, from 5:00 UTC to 4:00 UTC, and November 1 has 25, from 4:00 to 5:00.
    for (name, moment) in [
        ("March 8, first", "2026-03-08T05:00:00Z"),
        ("March 8, last", "2026-03-09T03:59:59Z"),
        ("March 9, first", "2026-03-09T04:00:00Z"),
        ("November 1, first", "2026-11-01T04:00:00Z"),
        ("November 1, last", "2026-11-02T04:59:59Z"),
        ("November 2, first", "2026-11-02T05:00:00Z"),
    ] {
        recorded_at(name, moment).await?;
    }

    for (date, day) in [("2026-03-08", "March 8"), ("2026-11-01", "November 1")] {
        assert_eq!(
            listed(&app, &admin, &format!("date={date}&tz=America/Toronto")).await,
            entries(&[
                ("updated", &format!("{day}, first")),
                ("updated", &format!("{day}, last"))
            ])
        );
    }

    Ok(())
}

#[laravel::test]
async fn an_invalid_date_is_ignored_and_the_links_keep_a_valid_one(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    for invalid in ["nonsense", "2026-02-30", "9999-12-31", "0000-01-01", "-009999-01-01"] {
        for name in ["date", "from", "to"] {
            page(&app, &admin, &format!("{name}={invalid}&tz=America/Toronto"))
                .await
                .assert_inertia()
                .has_count("entries.data", 1)
                .equals(&format!("filters.{name}"), json!(null))
                .equals("filters.tz", json!(null));
        }
    }
    page(&app, &admin, "date=2099-12-18&from=2026-12-01&to=2099-12-19")
        .await
        .assert_inertia()
        .has_count("entries.data", 0)
        .equals("filters.date", "2099-12-18")
        .equals("filters.from", json!(null))
        .equals("filters.to", json!(null))
        .satisfies("entries.first_page_url", |url: String| {
            url.contains("date=2099-12-18") && !url.contains("from=") && !url.contains("to=")
        });
    page(
        &app,
        &admin,
        "date=nonsense&from=2026-12-01&to=2099-12-18&tz=America/Toronto",
    )
    .await
    .assert_inertia()
    .equals("filters.from", "2026-12-01")
    .equals("filters.to", "2099-12-18")
    .equals("filters.tz", "America/Toronto")
    .satisfies("entries.first_page_url", |url: String| {
        url.contains("from=2026-12-01&to=2099-12-18&tz=America") && !url.contains("date=")
    });

    Ok(())
}

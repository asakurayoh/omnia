use app::actions::{journal as actions, memberships};
use app::models::{JournalEntry, Role, Space, User};
use app::support::journal::{details, title};
use app::support::locale::Locale;
use app::testing::{create_committing, install, journal, rebuild_database, sources};
use laravel::model::{create, update};
use laravel::str::Ulid;
use serde_json::Value;
use tenancy::testing::prelude::*;

/// The manager of the space.
async fn manager(space: &Space) -> laravel::Result<User> {
    let user = create!(User::factory() { name: "Sam" }).await?;
    memberships::add(&user, space, Role::Manager).await?;

    Ok(user)
}

#[laravel::test]
async fn the_journal_tells_who_did_what_newest_first(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let family = create!(Space::factory() { address: "famille" }).await?;
    let mut sam = manager(&family).await?;
    actions::record(
        &family,
        &sam,
        "member.role_changed",
        json!({ "role": { "from": "reader", "to": "member" }, "name": "Lou" }),
    )
    .await;
    // The journal keeps the name of that time...
    update!(sam { name: "Samuel" }).await?;
    app.travel(1.minute());
    actions::record(&family, &sam, "space.closed", json!({})).await;

    app.get("/famille/journal")
        .acting_as(&sam)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Spaces/Journal")
        .has_count("entries", 2)
        .equals("entries.0.who", "Samuel")
        .equals("entries.0.what", "Espace fermé")
        .equals("entries.0.details", json!([]))
        .equals("entries.1.who", "Sam")
        .equals("entries.1.what", "Rôle changé")
        .equals(
            "entries.1.details",
            json!([
                { "label": "Nom", "value": "Lou" },
                { "label": "Rôle", "value": "Lecteur → Membre" },
            ]),
        );

    Ok(())
}

#[laravel::test]
async fn the_journal_has_pages(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let family = create!(Space::factory() { address: "famille" }).await?;
    let sam = manager(&family).await?;
    let open = async |query: &str| app.get(format!("/famille/journal{query}")).acting_as(&sam).await;
    open("")
        .await
        .assert_inertia()
        .has_count("entries", 0)
        .equals("pages", json!({ "path": "/famille/journal", "current": 1, "last": 1 }));
    for number in 1..=26 {
        actions::record(&family, &sam, "space.changed", json!({ "number": number })).await;
    }

    open("")
        .await
        .assert_inertia()
        .has_count("entries", 25)
        .equals("entries.0.details.0.value", "26")
        .equals("pages.last", 2);
    open("?page=2")
        .await
        .assert_inertia()
        .has_count("entries", 1)
        .equals("entries.0.details.0.value", "1");
    open("?page=9").await.assert_redirect_to("/famille/journal?page=2");

    Ok(())
}

#[laravel::test]
async fn entries_of_the_same_instant_keep_their_order(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let family = create!(Space::factory() { address: "famille", language: Locale::En }).await?;
    let sam = manager(&family).await?;
    // The time stands still from here, and the IDs are in the opposite order...
    app.travel(1.minute());
    let actions = ["space.closed", "space.reopened", "space.changed"];
    family
        .run(async {
            for (number, action) in actions.into_iter().enumerate() {
                let id: Ulid = format!("01jgfjjz0000000000000000{:02}", 9 - number).parse()?;
                create!(JournalEntry { id: id, action: action }).await?;
            }

            Ok::<_, laravel::Error>(())
        })
        .await?;

    let recorded: Vec<_> = journal(&family)
        .await?
        .into_iter()
        .map(|(_, action, _)| action)
        .collect();
    assert_eq!(recorded, actions);
    app.get("/famille/journal")
        .acting_as(&sam)
        .await
        .assert_inertia()
        .equals("entries.0.what", "Space changed")
        .equals("entries.1.what", "Space reopened")
        .equals("entries.2.what", "Space closed");

    Ok(())
}

#[laravel::test]
async fn the_journal_never_shows_an_entry_of_another_space() -> laravel::Result<()> {
    let app = create_committing("test_journal_isolation");

    app.scope(async || {
        rebuild_database(&app).await;
        install(Locale::En).await?;
        let family = create!(Space::factory() { address: "famille" }).await?;
        let club = create!(Space::factory() { address: "club" }).await?;
        let sam = manager(&family).await?;
        memberships::add(&sam, &club, Role::Manager).await?;
        for (space, action) in [(&family, "space.closed"), (&club, "space.reopened")] {
            actions::record(space, &sam, action, json!({})).await;
        }

        for (address, what) in [("famille", "Espace fermé"), ("club", "Espace rouvert")] {
            app.get(format!("/{address}/journal"))
                .acting_as(&sam)
                .await
                .assert_ok()
                .assert_inertia()
                .has_count("entries", 1)
                .equals("entries.0.what", what);
        }

        Ok(())
    })
    .await
}

#[laravel::test]
async fn an_entry_of_an_unknown_kind_is_shown_as_it_is(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let family = create!(Space::factory() { address: "famille" }).await?;
    let sam = manager(&family).await?;
    family
        .run(async {
            create!(JournalEntry {
                action: "item.lent",
                details: json!({ "days": 3, "to": ["Lou"], "from": null, "role": "guest", "email": { "from": null, "to": "a@b.c" } })
            })
            .await
        })
        .await?;

    app.get("/famille/journal")
        .acting_as(&sam)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("entries.0.who", Value::Null)
        .equals("entries.0.what", "item.lent")
        .equals(
            "entries.0.details",
            json!([
                { "label": "Courriel", "value": "— → a@b.c" },
                { "label": "Rôle", "value": "guest" },
                { "label": "to", "value": "[\"Lou\"]" },
                { "label": "days", "value": "3" },
                { "label": "from", "value": "—" },
            ]),
        );
    assert_eq!(details(&json!("text")), []);

    Ok(())
}

/// Every text like `space.closed` in the actions is the code of an entry.
#[laravel::test]
async fn every_action_recorded_has_a_title(_app: Application) {
    let sources = sources("src/actions", &["rs"]);
    let codes: Vec<_> = sources
        .split('"')
        .filter(|text| {
            text.split_once('.').is_some_and(|(subject, verb)| {
                [subject, verb].iter().all(|word| {
                    !word.is_empty() && word.chars().all(|letter| letter.is_ascii_lowercase() || letter == '_')
                })
            })
        })
        .collect();
    assert!(codes.contains(&"space.closed"));

    for code in codes {
        assert!(title(code).is_some(), "give `{code}` a title in src/support/journal.rs");
    }
}

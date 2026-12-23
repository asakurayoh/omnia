//! The table that places the hyphens of ISBNs: its update from the agency's file, the titles that follow it, and the
//! copy the page gets. Nothing here reaches the network.

use app::actions::isbn_table::{self, FILE_URL, LARGEST_FILE, Refused, USER_AGENT, Updated};
use app::models::{
    Entity, EntityField, EntityType, EntityTypeProperty, Header, HeaderEntry, HeaderTemplate, IsbnTable, PropertyKind,
    PropertyRules, PropertyValues, TextFormat, User,
};
use app::testing::{isbn_agency, isbn_file, isbn_file_date};
use laravel::http::client;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use spatie_activitylog::Activity;

const ISBN: &str = "9782764622797";
const FORMER_TITLE: &str = "978-2-76-462279-7";
const TITLE: &str = "978-2-7646-2279-7";

/// Rules like those of the group 978-2: a gap, then publishers of 2, then of 4 digits.
const RULES: &[(&str, usize)] = &[("0100000-1999999", 2), ("7000000-8399999", 4)];
/// The same with other publishers.
const NEW_RULES: &[(&str, usize)] = &[("0100000-1999999", 2), ("7000000-8399999", 3)];

/// Update the table from a file of the group 978-2, made in that many days.
async fn updated(days: i64, rules: &[(&str, usize)]) -> laravel::Result<Result<Updated, Refused>> {
    let _agency = isbn_agency(&isbn_file(&isbn_file_date(days), "978-2", rules));

    isbn_table::update().await
}

async fn table() -> laravel::Result<Option<Value>> {
    Ok(IsbnTable::query().first().await?.map(|table| json!(table)))
}

fn entry(property: &EntityTypeProperty, fields: &[&EntityTypeProperty]) -> HeaderEntry {
    HeaderEntry {
        property: property.id,
        prefix: String::new(),
        suffix: String::new(),
        secondary: false,
        fields: fields
            .iter()
            .map(|field| EntityField {
                property: field.id,
                prefix: String::new(),
                suffix: String::new(),
                secondary: false,
            })
            .collect(),
    }
}

/// An entity type titled by its `entry`, a property that is an ISBN, or that links to `linked`.
async fn entity_type(linked: Option<&EntityType>) -> laravel::Result<(EntityType, EntityTypeProperty)> {
    let entity_type = EntityType::factory().create().await?;
    let isbn = PropertyRules {
        format: Some(TextFormat::Isbn),
        ..PropertyRules::default()
    };
    let property = create!(entity_type.properties() {
        label: "Shown",
        slug: "shown",
        kind: if linked.is_some() { PropertyKind::Entity } else { PropertyKind::Text },
        required: false,
        linked_entity_type_id: linked.map(|linked| linked.id),
        rules: linked.is_none().then_some(isbn),
        position: 0,
    })
    .await?;

    Ok((entity_type, property))
}

async fn titled_by(entity_type: &mut EntityType, entry: HeaderEntry) -> laravel::Result<()> {
    let header = Header {
        templates: vec![HeaderTemplate {
            title: vec![entry],
            subtitle: vec![],
        }],
        ..Header::default()
    };
    update!(entity_type { header }).await?;

    Ok(())
}

/// An entity with a title stored before, whatever its type gives now.
async fn entity(property: &EntityTypeProperty, value: Value, title: &str) -> laravel::Result<Entity> {
    create!(Entity::factory() {
        entity_type_id: property.entity_type_id,
        values: PropertyValues::from([(property.id, value)]),
        title: Some(title.to_owned()),
    })
    .await
}

async fn title_of(entity: &Entity) -> laravel::Result<Option<String>> {
    Ok(Entity::find_or_fail(entity.id).await?.title)
}

/// An edition, stored with the title it had before the table.
async fn edition() -> laravel::Result<Entity> {
    let (mut editions, isbn) = entity_type(None).await?;
    titled_by(&mut editions, entry(&isbn, &[])).await?;

    entity(&isbn, json!(ISBN), FORMER_TITLE).await
}

#[laravel::test]
async fn the_file_comes_from_the_agency_and_says_nothing_about_omnia(_app: Application) -> laravel::Result<()> {
    let date = isbn_file_date(0);
    let agency = isbn_agency(&isbn_file(&date, "978-2", RULES));

    assert_eq!(isbn_table::update().await?.expect("an update"), Updated::Replaced);

    agency.assert_sent_count(1);
    agency.assert_sent(|request| {
        request.url() == "https://www.isbn-international.org/export_rangemessage.xml"
            && request.has_header("user-agent", USER_AGENT)
            && request.headers().len() == 1
            && request.body().is_empty()
    });
    let table = IsbnTable::query().first_or_fail().await?;
    assert_eq!(
        json!(table.ranges),
        json!({ "978-2": [[0, 0], [100_000, 2], [2_000_000, 0], [7_000_000, 4], [8_400_000, 0]] })
    );
    assert_eq!(
        table.published_at.strftime("%a, %d %b %Y %H:%M:%S UTC").to_string(),
        date
    );

    Ok(())
}

#[laravel::test]
async fn an_update_corrects_the_titles_only_when_the_ranges_change(app: Application) -> laravel::Result<()> {
    let edition = edition().await?;

    // The first one always counts as a change.
    assert_eq!(updated(0, RULES).await?.expect("an update"), Updated::Replaced);
    assert_eq!(title_of(&edition).await?.as_deref(), Some(TITLE));

    let before = table().await?;
    update!(Entity::query().filter(Entity::id.eq(edition.id)) { title: Some("Untouched".to_owned()) }).await?;
    app.travel(7.days());
    assert_eq!(updated(0, RULES).await?.expect("an update"), Updated::Unchanged);
    assert_eq!(title_of(&edition).await?.as_deref(), Some("Untouched"));
    assert_eq!(table().await?, before);

    assert_eq!(updated(0, NEW_RULES).await?.expect("an update"), Updated::Replaced);
    assert_eq!(title_of(&edition).await?.as_deref(), Some("978-2-764-62279-7"));
    assert_eq!(IsbnTable::query().count().await?, 1);

    // Neither what is stored, nor the activity log, which has no entry for a title.
    let stored = Entity::find_or_fail(edition.id).await?;
    assert_eq!(stored.values, edition.values);
    assert_eq!(
        Activity::query()
            .filter(Activity::event.eq("updated"))
            .filter(Activity::log_name.eq("entities"))
            .count()
            .await?,
        0
    );

    Ok(())
}

#[laravel::test]
async fn an_update_reaches_the_titles_that_show_the_isbn_of_another_entity(_app: Application) -> laravel::Result<()> {
    let (mut editions, isbn) = entity_type(None).await?;
    titled_by(&mut editions, entry(&isbn, &[])).await?;
    let edition = entity(&isbn, json!(ISBN), FORMER_TITLE).await?;
    let link = json!([edition.id]);

    let (mut by_field, field_link) = entity_type(Some(&editions)).await?;
    titled_by(&mut by_field, entry(&field_link, &[&isbn])).await?;
    let copy = entity(&field_link, link.clone(), FORMER_TITLE).await?;

    let (mut by_title, title_link) = entity_type(Some(&editions)).await?;
    titled_by(&mut by_title, entry(&title_link, &[])).await?;
    let review = entity(&title_link, link, FORMER_TITLE).await?;

    updated(0, RULES).await?.expect("an update");

    for shown in [&edition, &copy, &review] {
        assert_eq!(title_of(shown).await?.as_deref(), Some(TITLE));
    }

    Ok(())
}

#[laravel::test]
async fn an_update_leaves_alone_the_types_whose_title_shows_no_isbn(_app: Application) -> laravel::Result<()> {
    let (mut authors, _) = entity_type(None).await?;
    let name = create!(authors.properties() {
        label: "Name",
        slug: "name",
        kind: PropertyKind::Text,
        required: false,
        position: 1,
    })
    .await?;
    titled_by(&mut authors, entry(&name, &[])).await?;
    // What a new computation would replace.
    let author = entity(&name, json!("Frank Herbert"), "Untouched").await?;

    updated(0, RULES).await?.expect("an update");

    assert_eq!(title_of(&author).await?.as_deref(), Some("Untouched"));

    Ok(())
}

#[laravel::test]
async fn a_failure_leaves_the_table_and_the_titles(_app: Application) -> laravel::Result<()> {
    let edition = edition().await?;
    updated(0, RULES).await?.expect("an update");
    let before = table().await?;

    let today = &isbn_file_date(0);
    let whole = isbn_file(today, "978-2", NEW_RULES);
    let unreadable = [
        String::new(),
        "<html><body>Maintenance</body></html>".to_owned(),
        whole[..whole.len() / 2].to_owned(),
        whole.replace(today, "soon"),
        whole.replace("Group>", "Country>"),
        isbn_file(today, "978-2", &[("0000000-1999999", 9)]),
        isbn_file(today, "978-2", &[("0000000-1999999", 8)]),
        whole.replace("<Length>3<", &format!("<Length>{}<", usize::MAX)),
        isbn_file(today, "978-2", &[("000-199", 2)]),
        isbn_file(today, "978-2", &[("5000000-1999999", 2)]),
        isbn_file(today, "978-2", &[("0000000-1999999", 2), ("1000000-2999999", 3)]),
        isbn_file(today, "977-2", NEW_RULES),
        isbn_file(today, "978-123456", NEW_RULES),
        isbn_file(today, "978", NEW_RULES),
    ];
    for file in unreadable {
        let _agency = isbn_agency(&file);
        let refused = isbn_table::update().await?;
        assert!(matches!(refused, Err(Refused::Unreadable)), "{refused:?} for {file}");
    }

    let twice = whole.replace(
        "  </RegistrationGroups>",
        "<Group><Prefix>978-21</Prefix><Rules></Rules></Group></RegistrationGroups>",
    );
    let _twice = isbn_agency(&twice);
    assert!(matches!(isbn_table::update().await?, Err(Refused::Unreadable)));

    let older = updated(-7, NEW_RULES).await?;
    assert!(matches!(older, Err(Refused::Older)), "{older:?}");
    let future = updated(7, NEW_RULES).await?;
    assert!(matches!(future, Err(Refused::FromTheFuture)), "{future:?}");

    let _large = isbn_agency(&format!("{whole}{}", "\n".repeat(LARGEST_FILE)));
    assert!(matches!(isbn_table::update().await?, Err(Refused::TooLarge)));

    for answer in [500, 404, 302] {
        let _down = client::fake().with(FILE_URL, answer);
        assert!(
            matches!(isbn_table::update().await?, Err(Refused::Download(_))),
            "{answer}"
        );
    }
    let _unreachable = client::fake().with(FILE_URL, client::failed_connection());
    assert!(matches!(isbn_table::update().await?, Err(Refused::Download(_))));

    assert_eq!(table().await?, before);
    assert_eq!(title_of(&edition).await?.as_deref(), Some(TITLE));

    Ok(())
}

#[laravel::test]
async fn the_command_says_what_it_did(app: Application) -> laravel::Result<()> {
    {
        let _agency = isbn_agency(&isbn_file(&isbn_file_date(0), "978-2", RULES));
        app.command("isbn:update")
            .await
            .assert_successful()
            .assert_error_output_contains("The ISBN table is updated");
        app.command("isbn:update")
            .await
            .assert_successful()
            .assert_error_output_contains("already up to date");
    }

    let _down = client::fake().with(FILE_URL, 503);
    app.command("isbn:update")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("The ISBN table wasn't updated");

    Ok(())
}

#[laravel::test]
async fn an_entity_saved_after_an_update_has_its_hyphens(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (mut editions, isbn) = entity_type(None).await?;
    titled_by(&mut editions, entry(&isbn, &[])).await?;
    let save = async |number: &str| {
        app.post("/entities")
            .acting_as(&user)
            .json(json!({ "entity_type_id": editions.id, "values": { isbn.id.to_string(): number } }))
            .await
            .assert_ok();
        Entity::query().order_by(Entity::id.desc()).first_or_fail().await
    };

    // Before the first update, with the table Omnia ships with.
    assert_eq!(save(ISBN).await?.title.as_deref(), Some(TITLE));

    updated(0, NEW_RULES).await?.expect("an update");
    assert_eq!(save("9782764600009").await?.title.as_deref(), Some("978-2-764-60000-9"));

    Ok(())
}

#[laravel::test]
async fn a_page_gets_the_table_once_and_again_after_an_update(app: Application) -> laravel::Result<()> {
    let user = User::factory().admin().create().await?;
    // Once the frontend assets are built, an Inertia visit without their version is refused as outdated.
    let first_visit = app.get("/").acting_as(&user).await.assert_ok().assert_inertia();
    let asset_version = &first_visit.page().version;
    let visit = async |known: &str| -> Value {
        app.get("/")
            .acting_as(&user)
            .header("X-Inertia", "true")
            .header("X-Inertia-Version", asset_version)
            .header("X-Inertia-Except-Once-Props", known)
            .await
            .assert_ok()
            .json()
    };
    let key_of = |page: &Value| -> String {
        let keys = page["onceProps"].as_object().expect("the props sent once");
        keys.keys().next().expect("the table's key").clone()
    };

    let shipped = visit("").await;
    assert_eq!(shipped["props"]["isbnRanges"]["978-2"][0], json!([0, 2]));
    let shipped_key = key_of(&shipped);
    assert!(visit(&shipped_key).await["props"].get("isbnRanges").is_none());

    updated(0, RULES).await?.expect("an update");
    let page = visit(&shipped_key).await;
    assert_eq!(page["props"]["isbnRanges"]["978-2"][0], json!([0, 0]));
    assert!(visit(&key_of(&page)).await["props"].get("isbnRanges").is_none());

    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .missing("isbnRanges");

    Ok(())
}

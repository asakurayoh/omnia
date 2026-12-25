//! The dates of properties: what they accept, the precision that an administrator fixes, the period that filters them,
//! and the titles that show them.

use app::models::{
    DatePrecision, Entity, EntityField, EntityType, EntityTypeProperty, Header, HeaderEntry, HeaderTemplate, Item,
    ItemType, ItemTypeProperty, LinkValue, Locale, PartialDate, PropertyKind, PropertyRules, PropertyValues,
    SharedProperty, User,
};
use app::testing::last_activity;
use laravel::Application;
use laravel::model::{create, update};
use laravel::str::Ulid;
use laravel::testing::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct DateCase {
    text: String,
    precision: Option<DatePrecision>,
    #[serde(default)]
    en: String,
    #[serde(default)]
    fr: String,
}

/// `resources/js/lib/dates.test.ts` runs the same cases in the browser's version.
#[test]
fn a_date_is_read_and_shown_as_the_page_does() {
    let cases: Vec<DateCase> = serde_json::from_str(include_str!("fixtures/dates.json")).expect("the cases");

    for case in cases {
        let date = PartialDate::parse(&case.text);
        assert_eq!(date.map(PartialDate::precision), case.precision, "{}", case.text);
        if let Some(date) = date {
            assert_eq!(date.to_string(), case.text);
            assert_eq!(date.show(Locale::En), case.en, "{}", case.text);
            assert_eq!(date.show(Locale::Fr), case.fr, "{}", case.text);
        }
    }
}

fn precision(precision: DatePrecision) -> PropertyRules {
    PropertyRules {
        precision: Some(precision),
        ..PropertyRules::default()
    }
}

/// What a property associates with each of its entities.
fn published_on(rules: Option<PropertyRules>) -> LinkValue {
    LinkValue {
        label: Some("Published on".into()),
        kind: PropertyKind::Date,
        entity_type_id: None,
        required: false,
        rules,
    }
}

async fn item_type(plural: &str) -> laravel::Result<ItemType> {
    create!(ItemType::factory() {
        singular: plural.trim_end_matches('s'),
        plural,
        slug: plural.to_lowercase(),
    })
    .await
}

/// A property that is a date of its own.
async fn first_published(
    item_type: &ItemType,
    rules: Option<PropertyRules>,
    shared: Option<Ulid>,
) -> laravel::Result<ItemTypeProperty> {
    create!(item_type.properties() {
        shared_property_id: shared,
        label: "First published",
        slug: "first-published",
        kind: PropertyKind::Date,
        required: false,
        rules,
        position: 0,
    })
    .await
}

/// A property that associates a date with each of its publishers.
async fn publishers(
    item_type: &ItemType,
    publishers: &EntityType,
    rules: Option<PropertyRules>,
) -> laravel::Result<ItemTypeProperty> {
    create!(item_type.properties() {
        label: "Publishers",
        slug: "publishers",
        kind: PropertyKind::Entity,
        required: false,
        entity_type_id: Some(publishers.id),
        multiple: true,
        link_value: Some(published_on(rules)),
        position: 1,
    })
    .await
}

async fn item(property: &ItemTypeProperty, value: Value) -> laravel::Result<Item> {
    create!(Item::factory() {
        item_type_id: property.item_type_id,
        values: PropertyValues::from([(property.id, value)]),
    })
    .await
}

/// The property as the Properties dialog sends it, with these rules, for itself or for what it associates.
fn with_rules(property: &ItemTypeProperty, rules: &Value) -> Value {
    let mut field = serde_json::to_value(property).expect("a property serializes");
    if property.link_value.is_some() {
        field["link_value"]["rules"] = rules.clone();
    } else {
        field["rules"] = rules.clone();
    }

    json!({ "properties": [field] })
}

#[laravel::test]
async fn a_date_is_saved_with_its_precision_and_one_that_does_not_exist_is_refused(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let property = first_published(&item_type("Books").await?, None, None).await?;
    let field = format!("values.{}", property.id);
    let save = |value: Value| {
        app.post("/items").acting_as(&user).json(json!({
            "item_type_id": property.item_type_id, "values": { property.id.to_string(): value },
        }))
    };

    for date in ["1965", "1965-08", "1965-08-01"] {
        save(json!(date)).await.assert_redirect_to("/");
        let item = Item::query().order_by(Item::id.desc()).first_or_fail().await?;
        assert_eq!(item.values[&property.id], date);
    }
    for (value, message) in [
        (json!("1965-02-30"), "errors.date"),
        (json!("yesterday"), "errors.date"),
        (json!(1965), "errors.invalid"),
    ] {
        save(value).await.assert_invalid_messages(&[(&field, message)]);
    }

    Ok(())
}

#[laravel::test]
async fn a_fixed_precision_refuses_the_others_even_beside_an_entity(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let books = item_type("Books").await?;
    let publisher_type = EntityType::factory().create().await?;
    let publisher = create!(Entity::factory() { entity_type_id: publisher_type.id }).await?;
    let own = first_published(&books, Some(precision(DatePrecision::Month)), None).await?;
    let linked = publishers(&books, &publisher_type, Some(precision(DatePrecision::Year))).await?;
    let save = |own_date: &str, linked_date: &str| {
        app.post("/items").acting_as(&user).json(json!({
            "item_type_id": books.id,
            "values": {
                own.id.to_string(): own_date,
                linked.id.to_string(): [{ "entity": publisher.id, "value": linked_date }],
            },
        }))
    };

    save("1965-08", "1965").await.assert_redirect_to("/");
    save("1965-08-01", "1965-08").await.assert_invalid_messages(&[
        (&format!("values.{}", own.id), "errors.date_month"),
        (&format!("values.{}.0", linked.id), "errors.date_year"),
    ]);
    update!(ItemTypeProperty::query().filter(ItemTypeProperty::id.eq(own.id)) {
        rules: Some(precision(DatePrecision::Day))
    })
    .await?;
    save("1965", "1965")
        .await
        .assert_invalid_messages(&[(&format!("values.{}", own.id), "errors.date_day")]);

    Ok(())
}

#[laravel::test]
async fn only_a_date_keeps_a_precision(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let property = first_published(&item_type("Books").await?, None, None).await?;
    let save = |kind: &str, rules: Value| {
        let mut form = with_rules(&property, &rules);
        form["properties"][0]["kind"] = json!(kind);

        app.put(format!("/item-types/{}/properties", property.item_type_id))
            .acting_as(&admin)
            .json(form)
    };
    let rules = json!({ "precision": "year", "min": 1 });

    for (kind, expected) in [("date", json!({ "precision": "year" })), ("text", Value::Null)] {
        save(kind, rules.clone()).await.assert_redirect_to("/item-types");
        assert_eq!(
            json!(ItemTypeProperty::find_or_fail(property.id).await?.rules),
            expected,
            "{kind}"
        );
    }
    save("date", json!({ "precision": "week" }))
        .await
        .assert_invalid_messages(&[("properties.0.rules.precision", "errors.invalid")]);

    Ok(())
}

#[laravel::test]
async fn a_precision_is_fixed_only_when_every_saved_date_has_it(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let publisher_type = EntityType::factory().create().await?;
    let publisher = create!(Entity::factory() { entity_type_id: publisher_type.id }).await?;
    let own = first_published(&item_type("Books").await?, None, None).await?;
    let linked = publishers(&item_type("Films").await?, &publisher_type, None).await?;
    for date in ["1965-08", "1965-09", "1990-05-01"] {
        item(&own, json!(date)).await?;
    }
    let link = |date: &str| json!({ "entity": publisher.id, "value": date });
    item(&linked, json!([link("1965"), link("1990"), { "entity": publisher.id }])).await?;
    item(&linked, json!([link("1965"), link("1990-05-01")])).await?;
    item(&linked, json!([{ "entity": publisher.id }])).await?;

    // The page counts them by the precisions that each has.
    app.get("/item-types").acting_as(&admin).await.assert_inertia().equals(
        "dateItemCounts",
        json!({
            own.id.to_string(): [
                { "precisions": ["month"], "count": 2 },
                { "precisions": ["day"], "count": 1 },
            ],
            linked.id.to_string(): [
                { "precisions": ["year"], "count": 1 },
                { "precisions": ["year", "day"], "count": 1 },
            ],
        }),
    );

    for (property, field, fixed) in [
        (&own, "rules.precision", "month"),
        (&linked, "link_value.rules.precision", "year"),
    ] {
        let save = |rules: Value| {
            app.put(format!("/item-types/{}/properties", property.item_type_id))
                .acting_as(&admin)
                .json(with_rules(property, &rules))
        };
        save(json!({ "precision": fixed }))
            .await
            .assert_invalid_messages(&[(&format!("properties.0.{field}"), "errors.property_precision")]);

        // Without those precise to the day, every date left has the precision.
        for item in Item::query()
            .filter(Item::item_type_id.eq(property.item_type_id))
            .get()
            .await?
        {
            if json!(item.values).to_string().contains("1990-05-01") {
                item.delete().await?;
            }
        }
        save(json!({ "precision": fixed }))
            .await
            .assert_redirect_to("/item-types");
        // It can always be chosen in the form again.
        save(Value::Null).await.assert_redirect_to("/item-types");
    }

    Ok(())
}

#[laravel::test]
async fn the_dates_of_entities_and_of_every_type_that_shares_a_property_refuse_a_precision(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = EntityType::factory().create().await?;
    let born = create!(authors.properties() {
        label: "Born",
        slug: "born",
        kind: PropertyKind::Date,
        required: false,
        position: 0,
    })
    .await?;
    create!(Entity::factory() {
        entity_type_id: authors.id,
        values: PropertyValues::from([(born.id, json!("1920-10-08"))]),
    })
    .await?;
    let mut field = json!(born);
    field["rules"] = json!({ "precision": "year" });
    app.put(format!("/entity-types/{}/properties", authors.id))
        .acting_as(&admin)
        .json(json!({ "properties": [field] }))
        .await
        .assert_invalid_messages(&[("properties.0.rules.precision", "errors.property_precision")]);
    app.get("/entity-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals(
            "dateEntityCounts",
            json!({ born.id.to_string(): [{ "precisions": ["day"], "count": 1 }] }),
        );

    let shared = create!(SharedProperty {
        label: "First published",
        slug: "first-published",
        kind: PropertyKind::Date,
    })
    .await?;
    for (plural, date) in [("Books", "1965"), ("Films", "1984-12"), ("Records", "1959-08-17")] {
        let property = first_published(&item_type(plural).await?, None, Some(shared.id)).await?;
        item(&property, json!(date)).await?;
    }
    app.put(format!("/item-types/shared-properties/{}", shared.id))
        .acting_as(&admin)
        .json(json!({ "property": {
            "label": "First published", "slug": "first-published", "kind": "date", "rules": { "precision": "year" },
        } }))
        .await
        .assert_invalid_messages(&[(
            "property.rules.precision",
            "errors.shared_property_precision?names=Films%2C+Records",
        )]);

    Ok(())
}

#[laravel::test]
async fn a_filter_finds_the_dates_in_another_one_or_that_overlap_a_period(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let property = first_published(&item_type("Books").await?, None, None).await?;
    for date in [
        "0476",
        "1964-12-31",
        "1965",
        "1965-02",
        "1965-02-28",
        "1965-03",
        "1965-03-01",
        "1990-12-31",
        "1991",
    ] {
        create!(Item::factory() {
            item_type_id: property.item_type_id,
            user_id: user.id,
            values: PropertyValues::from([(property.id, json!(date))]),
        })
        .await?;
    }
    create!(Item::factory() { item_type_id: property.item_type_id, user_id: user.id }).await?;
    let found = async |filter: &str| -> Vec<String> {
        let query: Vec<String> = filter
            .split('&')
            .map(|end| format!("filters[first-published]{end}"))
            .collect();
        let response = app
            .get(format!("/collection/books?{}", query.join("&")))
            .acting_as(&user)
            .await;
        let items = response.assert_ok().assert_inertia().prop("items").expect("the items")["data"].clone();
        let mut dates: Vec<String> = items
            .as_array()
            .expect("a page of items")
            .iter()
            .map(|item| {
                item["values"][property.id.to_string()]
                    .as_str()
                    .unwrap_or("")
                    .to_owned()
            })
            .collect();
        dates.sort();

        dates
    };

    assert_eq!(
        found("[from]=1965-03&[to]=1990").await,
        ["1965", "1965-03", "1965-03-01", "1990-12-31"]
    );
    assert_eq!(found("[from]=1965-03-02&[to]=1965-04").await, ["1965", "1965-03"]);
    assert_eq!(
        found("[from]=1965-02-28&[to]=1965-02-28").await,
        ["1965", "1965-02", "1965-02-28"]
    );
    assert_eq!(found("[from]=1990-12-31").await, ["1990-12-31", "1991"]);
    assert_eq!(found("[to]=1964").await, ["0476", "1964-12-31"]);
    assert_eq!(found("[from]=0476-05&[to]=0476-06").await, ["0476"]);
    // A date alone finds itself and those within it, not the less precise ones that it's in.
    assert_eq!(
        found("=1965").await,
        ["1965", "1965-02", "1965-02-28", "1965-03", "1965-03-01"]
    );
    assert_eq!(found("=1965-02").await, ["1965-02", "1965-02-28"]);
    assert_eq!(found("=1965-02-28").await, ["1965-02-28"]);
    assert_eq!(found("=0476").await, ["0476"]);
    assert_eq!(found("=1992").await, [""; 0]);
    // What isn't a date is left out.
    for ignored in ["=196", "=1965-02-30", "[from]=1965-02-30", "[from]="] {
        assert_eq!(found(ignored).await.len(), 10, "{ignored}");
    }

    Ok(())
}

fn entry(property: Ulid, fields: Vec<EntityField>) -> HeaderEntry {
    HeaderEntry {
        property,
        prefix: String::new(),
        suffix: String::new(),
        secondary: false,
        fields,
    }
}

async fn titled_by(entity_type: &mut EntityType, entry: HeaderEntry) -> laravel::Result<()> {
    update!(entity_type {
        header: Header {
            templates: vec![HeaderTemplate {
                title: vec![entry],
                subtitle: Vec::new(),
            }],
            ..Header::default()
        },
    })
    .await
}

async fn title_of(entity: &Entity) -> laravel::Result<Option<String>> {
    Ok(Entity::find_or_fail(entity.id).await?.title)
}

#[laravel::test]
async fn the_titles_that_show_a_date_follow_the_language(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut events = create!(EntityType::factory() { slug: "events" }).await?;
    let day: EntityTypeProperty = create!(events.properties() {
        label: "Day",
        slug: "day",
        kind: PropertyKind::Date,
        required: true,
        position: 0,
    })
    .await?;
    titled_by(&mut events, entry(day.id, Vec::new())).await?;
    let mut talks = create!(EntityType::factory() { slug: "talks" }).await?;
    let event: EntityTypeProperty = create!(talks.properties() {
        label: "Event",
        slug: "event",
        kind: PropertyKind::Entity,
        linked_entity_type_id: Some(events.id),
        required: true,
        position: 0,
    })
    .await?;
    let shown = EntityField {
        property: day.id,
        prefix: String::new(),
        suffix: String::new(),
        secondary: false,
    };
    titled_by(&mut talks, entry(event.id, vec![shown])).await?;
    let save = |entity_type: &EntityType, property: &EntityTypeProperty, value: Value| {
        app.post("/entities")
            .acting_as(&user)
            .json(json!({ "entity_type_id": entity_type.id, "values": { property.id.to_string(): value } }))
    };

    save(&events, &day, json!("1965-08-01")).await.assert_ok();
    let opening = Entity::query().order_by(Entity::id.desc()).first_or_fail().await?;
    save(&talks, &event, json!([opening.id])).await.assert_ok();
    let talk = Entity::query()
        .filter(Entity::entity_type_id.eq(talks.id))
        .first_or_fail()
        .await?;
    assert_eq!(opening.title.as_deref(), Some("August 1, 1965"));
    assert_eq!(talk.title.as_deref(), Some("August 1, 1965"));

    let administrator = User::factory().admin().create().await?;
    app.put("/settings/general")
        .acting_as(&administrator)
        .form([("locale", "fr")])
        .await
        .assert_redirect_to("/settings");
    assert_eq!(title_of(&opening).await?.as_deref(), Some("1er août 1965"));
    assert_eq!(title_of(&talk).await?.as_deref(), Some("1er août 1965"));

    Ok(())
}

#[laravel::test]
async fn the_activity_log_knows_which_values_are_dates(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let property = first_published(&item_type("Books").await?, None, None).await?;

    app.post("/items")
        .acting_as(&user)
        .json(json!({
            "item_type_id": property.item_type_id, "values": { property.id.to_string(): "1965-08" },
        }))
        .await
        .assert_redirect_to("/");
    assert_eq!(last_activity().await?.properties["dates"], json!([property.id]));

    let book = Item::query().first_or_fail().await?;
    let history: Value = app
        .get(format!("/items/{}/history", book.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .json();
    assert_eq!(history["entries"][0]["properties"]["dates"], json!([property.id]));

    Ok(())
}

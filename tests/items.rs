use app::models::{Gender, Item, ItemType, ItemTypeProperty, LogName, PropertyKind, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use spatie_activitylog::Activity;

/// Books: Title (text, required), Summary (long text), Year (number) and Read (yes/no).
async fn books() -> laravel::Result<(ItemType, Vec<ItemTypeProperty>)> {
    let item_type = create!(ItemType::factory() {
        singular: "Book",
        plural: "Books",
        slug: "books",
        position: 0,
    })
    .await?;

    let mut properties = Vec::new();
    for (position, (label, kind, required)) in (0..).zip([
        ("Title", PropertyKind::Text, true),
        ("Summary", PropertyKind::LongText, false),
        ("Year", PropertyKind::Number, false),
        ("Read", PropertyKind::Boolean, false),
    ]) {
        properties.push(
            create!(item_type.properties() {
                label,
                slug: label.to_lowercase(),
                kind,
                required,
                position,
            })
            .await?,
        );
    }

    Ok((item_type, properties))
}

/// The values a form sends, by property, in the order of `books`.
fn values(properties: &[ItemTypeProperty], values: [Value; 4]) -> Value {
    Value::Object(
        properties
            .iter()
            .zip(values)
            .map(|(property, value)| (property.id.to_string(), value))
            .collect(),
    )
}

async fn item(user: &User, item_type: &ItemType, values: Value) -> laravel::Result<Item> {
    create!(Item::factory() {
        user_id: user.id,
        item_type_id: item_type.id,
        values: serde_json::from_value::<app::models::ItemValues>(values)?,
    })
    .await
}

async fn item_entries() -> laravel::Result<Vec<Activity>> {
    Activity::query()
        .filter(Activity::log_name.eq(LogName::Items.as_str()))
        .order_by(Activity::id)
        .get()
        .await
}

#[laravel::test]
async fn the_collection_shows_the_users_items_newest_first_and_every_item_type(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let (books, properties) = books().await?;
    let title = properties[0].id.to_string();
    let dune = item(&user, &books, json!({ &title: "Dune" })).await?;
    item(&other, &books, json!({ &title: "Not mine" })).await?;
    app.travel(1.minutes());
    let foundation = item(&user, &books, json!({ &title: "Foundation" })).await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Collection")
        .has_count("itemTypes", 1)
        .equals("itemTypes.0.singular", "Book")
        .has_count("itemTypes.0.properties", 4)
        .has_count("items", 2)
        .equals("items.0.id", foundation.id.to_string())
        .equals("items.1.id", dune.id.to_string())
        .equals("items.1.item_type_id", books.id.to_string())
        .equals(&format!("items.1.values.{title}"), "Dune")
        .missing("items.0.user_id");

    Ok(())
}

#[laravel::test]
async fn users_add_an_item_with_a_value_for_each_kind(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (books, properties) = books().await?;
    let summary = "A desert planet.\n\nA spice.".repeat(100);

    app.post("/items")
        .acting_as(&user)
        .json(json!({
            "item_type_id": books.id,
            "values": values(&properties, [json!("Dune"), json!(summary), json!(1965), json!(false)]),
        }))
        .await
        .assert_redirect_to("/");

    let item = Item::query().first_or_fail().await?;
    assert_eq!(item.user_id, user.id);
    assert_eq!(item.item_type_id, books.id);
    assert_eq!(
        serde_json::to_value(&*item.values)?,
        values(&properties, [json!("Dune"), json!(summary), json!(1965), json!(false)])
    );

    Ok(())
}

#[laravel::test]
async fn empty_values_are_left_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (books, properties) = books().await?;

    app.post("/items")
        .acting_as(&user)
        .json(json!({
            "item_type_id": books.id,
            "values": values(&properties, [json!("Dune"), json!("   "), json!(0), Value::Null]),
        }))
        .await
        .assert_redirect_to("/");

    let item = Item::query().first_or_fail().await?;
    assert_eq!(
        serde_json::to_value(&*item.values)?,
        json!({ properties[0].id.to_string(): "Dune", properties[2].id.to_string(): 0 })
    );

    Ok(())
}

#[laravel::test]
async fn values_are_checked_against_their_property(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (books, properties) = books().await?;
    let field = |index: usize| format!("values.{}", properties[index].id);

    app.post("/items")
        .acting_as(&user)
        .json(json!({
            "item_type_id": books.id,
            "values": values(&properties, [Value::Null, json!(12), json!(19.5), json!("yes")]),
        }))
        .await
        .assert_invalid_messages(&[
            (field(0).as_str(), "errors.required"),
            (field(1).as_str(), "errors.invalid"),
            (field(2).as_str(), "errors.whole_number"),
            (field(3).as_str(), "errors.invalid"),
        ]);

    app.post("/items")
        .acting_as(&user)
        .json(json!({
            "item_type_id": books.id,
            "values": values(&properties, [json!("D".repeat(256)), Value::Null, json!("1965"), Value::Null]),
        }))
        .await
        .assert_invalid_messages(&[
            (field(0).as_str(), "errors.too_long"),
            (field(2).as_str(), "errors.invalid"),
        ]);

    app.post("/items")
        .acting_as(&user)
        .json(json!({
            "item_type_id": books.id,
            "values": values(&properties, [json!("   "), Value::Null, Value::Null, Value::Null]),
        }))
        .await
        .assert_invalid_messages(&[(field(0).as_str(), "errors.required")]);

    app.post("/items")
        .acting_as(&user)
        .json(json!({
            "item_type_id": books.id,
            "values": { properties[0].id.to_string(): "Dune", "01ARZ3NDEKTSV4RRFFQ69G5FAV": "?" },
        }))
        .await
        .assert_invalid_messages(&[("values.01ARZ3NDEKTSV4RRFFQ69G5FAV", "errors.invalid")]);

    app.post("/items")
        .acting_as(&user)
        .json(json!({ "item_type_id": "01ARZ3NDEKTSV4RRFFQ69G5FAV", "values": {} }))
        .await
        .assert_invalid_messages(&[("item_type_id", "errors.invalid")]);

    assert_eq!(Item::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn users_edit_and_delete_their_items(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (books, properties) = books().await?;
    let dune = item(
        &user,
        &books,
        values(&properties, [json!("Dune"), Value::Null, json!(1965), Value::Null]),
    )
    .await?;
    let path = format!("/items/{}", dune.id);

    app.put(&path)
        .acting_as(&user)
        .json(json!({
            "values": values(&properties, [json!("Dune Messiah"), Value::Null, Value::Null, json!(true)]),
        }))
        .await
        .assert_redirect_to("/");
    let edited = Item::find_or_fail(dune.id).await?;
    assert_eq!(
        serde_json::to_value(&*edited.values)?,
        json!({ properties[0].id.to_string(): "Dune Messiah", properties[3].id.to_string(): true })
    );

    app.put(&path)
        .acting_as(&user)
        .json(json!({ "values": {} }))
        .await
        .assert_invalid_messages(&[(format!("values.{}", properties[0].id).as_str(), "errors.required")]);

    app.delete(&path).acting_as(&user).await.assert_redirect_to("/");
    assert_eq!(Item::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn users_cannot_change_the_items_of_others(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let (books, properties) = books().await?;
    let dune = item(
        &other,
        &books,
        values(&properties, [json!("Dune"), Value::Null, Value::Null, Value::Null]),
    )
    .await?;
    let path = format!("/items/{}", dune.id);

    app.put(&path)
        .acting_as(&user)
        .json(json!({ "values": values(&properties, [json!("Mine"), Value::Null, Value::Null, Value::Null]) }))
        .await
        .assert_forbidden();
    app.delete(&path).acting_as(&user).await.assert_forbidden();

    let kept = Item::find_or_fail(dune.id).await?;
    assert_eq!(kept.values.get(&properties[0].id), Some(&json!("Dune")));

    Ok(())
}

#[laravel::test]
async fn adding_editing_and_deleting_an_item_are_logged(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (books, properties) = books().await?;
    let title = properties[0].id.to_string();
    let year = properties[2].id.to_string();

    app.post("/items")
        .acting_as(&user)
        .json(json!({ "item_type_id": books.id, "values": { &title: "Dune", &year: 1965 } }))
        .await
        .assert_redirect_to("/");
    let path = format!("/items/{}", Item::query().first_or_fail().await?.id);
    app.put(&path)
        .acting_as(&user)
        .json(json!({ "values": { &title: "Dune Messiah", &year: 1965 } }))
        .await
        .assert_redirect_to("/");
    app.delete(&path).acting_as(&user).await.assert_redirect_to("/");

    let logged = item_entries().await?;
    let events: Vec<_> = logged
        .iter()
        .map(|activity| (activity.subject_type.clone(), activity.event.clone()))
        .collect();
    let item = || Some("item".to_owned());
    assert_eq!(
        events,
        [
            (item(), Some("created".to_owned())),
            (item(), Some("updated".to_owned())),
            (item(), Some("deleted".to_owned())),
        ]
    );

    for activity in &logged {
        assert_eq!(activity.causer_id.as_deref(), Some(user.id.to_string().as_str()));
        assert_eq!(activity.properties["item_type_id"], json!(books.id));
        assert_eq!(activity.properties["singular"], json!("Book"));
        assert_eq!(activity.properties["gender"], json!(Gender::Masculine));
        assert_eq!(activity.properties["labels"][&title], json!("Title"));
    }
    assert_eq!(
        logged[1].attribute_changes,
        json!({
            "old": { "values": { &title: "Dune", &year: 1965 } },
            "attributes": { "values": { &title: "Dune Messiah", &year: 1965 } },
        })
    );

    Ok(())
}

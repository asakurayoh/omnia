//! The properties of the `url` kind: a web address, with an optional text to show in its place.

use app::models::{
    Entity, EntityType, EntityTypeProperty, Item, ItemType, ItemTypeProperty, LogName, PropertyKind, PropertyValues,
    User,
};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use spatie_activitylog::Activity;

/// Books with a Website, which must have a value when `required`.
async fn books(required: bool) -> laravel::Result<ItemTypeProperty> {
    let item_type = create!(ItemType::factory() { singular: "Book", plural: "Books", slug: "books" }).await?;

    create!(item_type.properties() {
        label: "Website",
        slug: "website",
        kind: PropertyKind::Url,
        required,
        position: 0,
    })
    .await
}

/// The website of the last item added.
async fn latest_website(website: &ItemTypeProperty) -> laravel::Result<Value> {
    let item = Item::query().order_by(Item::id.desc()).first_or_fail().await?;

    Ok(item.values.get(&website.id).cloned().unwrap_or(Value::Null))
}

#[laravel::test]
async fn an_address_is_stored_with_its_scheme_and_its_text_when_it_has_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let website = books(false).await?;
    let longest = format!("https://example.com/{}", "a".repeat(2028));

    for (sent, stored) in [
        (
            json!({ "url": "https://www.example.com/dune", "text": "The book’s page" }),
            json!({ "url": "https://www.example.com/dune", "text": "The book’s page" }),
        ),
        (
            json!({ "url": "http://example.com" }),
            json!({ "url": "http://example.com" }),
        ),
        (
            json!({ "url": " example.com ", "text": "  " }),
            json!({ "url": "https://example.com" }),
        ),
        (json!({ "url": longest }), json!({ "url": longest })),
        (Value::Null, Value::Null),
    ] {
        // As JSON text too, the way a form with an image sends its values.
        for values in [
            json!({ website.id.to_string(): sent }),
            json!(json!({ website.id.to_string(): sent }).to_string()),
        ] {
            app.post("/items")
                .acting_as(&user)
                .json(json!({ "item_type_id": website.item_type_id, "values": values }))
                .await
                .assert_redirect_to("/");
            assert_eq!(latest_website(&website).await?, stored);
        }
    }

    Ok(())
}

#[laravel::test]
async fn an_address_that_is_not_a_safe_web_address_is_refused(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let website = books(true).await?;
    let too_long = format!("https://example.com/{}", "a".repeat(2029));

    for (sent, error) in [
        (json!({ "url": "javascript:alert(1)" }), "errors.url"),
        (json!({ "url": "java\nscript:alert(1)", "text": "Safe" }), "errors.url"),
        (
            json!({ "url": "data:text/html,<script>alert(1)</script>" }),
            "errors.url",
        ),
        (json!({ "url": "file:///etc/passwd" }), "errors.url"),
        (json!({ "url": "https://" }), "errors.url"),
        (json!({ "url": "https://someone:secret@example.com" }), "errors.url"),
        (json!({ "url": too_long }), "errors.too_long"),
        (
            json!({ "url": "https://example.com", "text": "a".repeat(256) }),
            "errors.too_long",
        ),
        (json!({ "url": "", "text": "The book’s page" }), "errors.required"),
        (json!({ "url": 1 }), "errors.invalid"),
        (
            json!({ "url": "https://example.com", "title": "Dune" }),
            "errors.invalid",
        ),
        (json!("https://example.com"), "errors.invalid"),
        (Value::Null, "errors.required"),
    ] {
        // No error of an address can be accepted, unlike that of a format.
        app.post("/items")
            .acting_as(&user)
            .json(json!({
                "item_type_id": website.item_type_id,
                "values": { website.id.to_string(): sent },
                "accept_format": [website.id],
            }))
            .await
            .assert_invalid_messages(&[(&format!("values.{}", website.id), error)]);
    }
    assert_eq!(Item::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn an_entity_has_addresses_too(app: Application) -> laravel::Result<()> {
    let user = User::factory().admin().create().await?;
    let publishers = create!(EntityType::factory() { plural: "Publishers", slug: "publishers" }).await?;
    let path = format!("/entity-types/{}/properties", publishers.id);
    app.put(&path)
        .acting_as(&user)
        .json(json!({ "properties": [{ "label": "Website", "slug": "website", "kind": "url", "required": false }] }))
        .await
        .assert_redirect_to("/entity-types");
    let website = EntityTypeProperty::query().first_or_fail().await?;

    let save = async |url: &str| {
        app.post("/entities")
            .acting_as(&user)
            .json(json!({ "entity_type_id": publishers.id, "values": { website.id.to_string(): { "url": url } } }))
            .await
    };
    save("javascript:alert(1)")
        .await
        .assert_invalid_messages(&[(&format!("values.{}", website.id), "errors.url")]);
    save("example.com").await.assert_valid(&[]);

    let entity = Entity::query().first_or_fail().await?;
    assert_eq!(
        entity.values.get(&website.id),
        Some(&json!({ "url": "https://example.com" }))
    );

    Ok(())
}

#[laravel::test]
async fn a_property_with_values_does_not_change_between_text_and_link(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let website = books(false).await?;
    let notes = create!(ItemTypeProperty {
        item_type_id: website.item_type_id,
        label: "Notes",
        slug: "notes",
        kind: PropertyKind::Text,
        required: false,
        position: 1,
    })
    .await?;
    create!(Item::factory() {
        user_id: admin.id,
        item_type_id: website.item_type_id,
        values: PropertyValues::from([
            (website.id, json!({ "url": "https://example.com" })),
            (notes.id, json!("https://example.com")),
        ]),
    })
    .await?;

    app.put(format!("/item-types/{}/properties", website.item_type_id))
        .acting_as(&admin)
        .json(json!({ "properties": [
            { "id": website.id, "label": "Website", "slug": "website", "kind": "text", "required": false },
            { "id": notes.id, "label": "Notes", "slug": "notes", "kind": "text", "required": false },
        ] }))
        .await
        .assert_invalid_messages(&[("properties.0.kind", "errors.property_in_use")]);
    app.put(format!("/item-types/{}/properties", website.item_type_id))
        .acting_as(&admin)
        .json(json!({ "properties": [
            { "id": website.id, "label": "Website", "slug": "website", "kind": "url", "required": false },
            { "id": notes.id, "label": "Notes", "slug": "notes", "kind": "url", "required": false },
        ] }))
        .await
        .assert_invalid_messages(&[("properties.1.kind", "errors.property_in_use")]);

    Ok(())
}

#[laravel::test]
async fn a_change_of_address_is_logged_with_its_text(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let website = books(false).await?;
    let before = json!({ "url": "https://example.com" });
    let after = json!({ "url": "https://example.com", "text": "The book’s page" });
    let item = create!(Item::factory() {
        user_id: user.id,
        item_type_id: website.item_type_id,
        values: PropertyValues::from([(website.id, before.clone())]),
    })
    .await?;

    app.put(format!("/items/{}", item.id))
        .acting_as(&user)
        .json(json!({ "values": { website.id.to_string(): after.clone() } }))
        .await;

    let entry = Activity::query()
        .filter(Activity::log_name.eq(LogName::Items.as_str()))
        .order_by(Activity::id.desc())
        .first_or_fail()
        .await?;
    let id = website.id.to_string();
    assert_eq!(entry.attribute_changes["old"]["values"][&id], before);
    assert_eq!(entry.attribute_changes["attributes"]["values"][&id], after);

    Ok(())
}

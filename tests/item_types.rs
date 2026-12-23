use app::models::{Gender, HeaderEntry, Item, ItemType, ItemTypeProperty, LogName, PropertyKind, PropertyValues, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use spatie_activitylog::Activity;

async fn item_type(plural: &str, position: i32, properties: &[(&str, &str)]) -> laravel::Result<ItemType> {
    let item_type = create!(ItemType::factory() {
        singular: plural.trim_end_matches('s'),
        plural,
        slug: plural.to_lowercase(),
        position,
    })
    .await?;

    for (position, (label, slug)) in (0..).zip(properties) {
        create!(item_type.properties() {
            label: *label,
            slug: *slug,
            kind: PropertyKind::Text,
            required: false,
            position,
        })
        .await?;
    }

    Ok(item_type)
}

fn comic_books(properties: Value, templates: Value) -> Value {
    json!({
        "singular": "Bande dessinée",
        "plural": "Bandes dessinées",
        "gender": "feminine",
        "slug": "bandes-dessinees",
        "properties": properties,
        "header": { "subtitle_position": "below", "templates": templates },
    })
}

fn property(label: &str, slug: &str) -> Value {
    json!({ "label": label, "slug": slug, "kind": "number", "required": true })
}

/// An item of `owner` with a value for each of `properties`.
async fn item_with_values(
    owner: &User,
    item_type: &ItemType,
    properties: &[&ItemTypeProperty],
) -> laravel::Result<Item> {
    let values: PropertyValues = properties
        .iter()
        .map(|property| (property.id, json!("value")))
        .collect();

    create!(Item::factory() {
        user_id: owner.id,
        item_type_id: item_type.id,
        values,
    })
    .await
}

async fn labels(item_type: &ItemType) -> laravel::Result<Vec<(String, String)>> {
    Ok(item_type
        .properties()
        .order_by(ItemTypeProperty::position)
        .get()
        .await?
        .into_iter()
        .map(|property| (property.label, property.slug))
        .collect())
}

#[laravel::test]
async fn administrators_see_the_item_types_in_their_order(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    item_type("DVDs", 1, &[("Réalisateur", "realisateur")]).await?;
    item_type("Livres", 0, &[("Auteur", "auteur"), ("Pages", "pages")]).await?;

    app.get("/item-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("ItemTypes/Index")
        .has_count("itemTypes", 2)
        .equals("itemTypes.0.plural", "Livres")
        .equals("itemTypes.0.slug", "livres")
        .equals("itemTypes.0.properties.0.label", "Auteur")
        .equals("itemTypes.0.properties.0.slug", "auteur")
        .equals("itemTypes.0.properties.1.label", "Pages")
        .equals("itemTypes.1.plural", "DVDs");

    Ok(())
}

#[laravel::test]
async fn other_users_cannot_manage_item_types(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let books = item_type("Livres", 0, &[("Auteur", "auteur")]).await?;
    let path = format!("/item-types/{}", books.id);

    app.get("/item-types").acting_as(&user).await.assert_forbidden();
    app.post("/item-types")
        .acting_as(&user)
        .json(comic_books(json!([property("Pages", "pages")]), json!([])))
        .await
        .assert_forbidden();
    app.put(&path)
        .acting_as(&user)
        .json(json!({ "singular": "Roman", "plural": "Romans", "gender": "masculine", "slug": "romans" }))
        .await
        .assert_forbidden();
    app.put(format!("{path}/properties"))
        .acting_as(&user)
        .json(json!({ "properties": [property("Pages", "pages")] }))
        .await
        .assert_forbidden();
    app.put(format!("{path}/header"))
        .acting_as(&user)
        .json(json!({ "header": { "subtitle_position": "below", "templates": [] } }))
        .await
        .assert_forbidden();
    app.put("/item-types/order")
        .acting_as(&user)
        .json(json!({ "ids": [books.id] }))
        .await
        .assert_forbidden();
    app.delete(&path).acting_as(&user).await.assert_forbidden();

    assert_eq!(ItemType::ordered().await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn administrators_create_an_item_type_with_its_properties(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    item_type("Livres", 4, &[]).await?;

    app.post("/item-types")
        .acting_as(&admin)
        .json(comic_books(
            json!([property("Scénariste", "scenariste"), property("Pages", "page-count")]),
            json!([{
                "title": [{ "property": "scenariste", "prefix": "", "suffix": "" }],
                "subtitle": [{ "property": "page-count", "prefix": " (", "suffix": " p.) " }],
            }]),
        ))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("ItemTypes/Index")
        .flash("toast.message", "item_types.created")
        .flash("toast.params.name", "Bandes dessinées");

    let created = ItemType::query()
        .filter(ItemType::plural.eq("Bandes dessinées"))
        .first_or_fail()
        .await?;
    assert_eq!(created.slug, "bandes-dessinees");
    assert_eq!(created.position, 5);
    assert_eq!(
        labels(&created).await?,
        [
            ("Scénariste".into(), "scenariste".into()),
            ("Pages".into(), "page-count".into())
        ]
    );
    let properties = created.properties().order_by(ItemTypeProperty::position).get().await?;
    let entry = |index: usize, prefix: &str, suffix: &str| HeaderEntry {
        property: properties[index].id,
        prefix: prefix.into(),
        suffix: suffix.into(),
        secondary: false,
        fields: vec![],
    };
    assert_eq!(created.header.templates.len(), 1);
    assert_eq!(created.header.templates[0].title, [entry(0, "", "")]);
    assert_eq!(created.header.templates[0].subtitle, [entry(1, " (", " p.) ")]);

    Ok(())
}

#[laravel::test]
async fn the_wizard_checks_the_name_before_the_properties(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    item_type("Livres", 0, &[]).await?;

    app.post("/item-types")
        .acting_as(&admin)
        .precognitive()
        .header("Precognition-Validate-Only", "singular,plural,gender,slug")
        .json(json!({ "singular": "Roman", "plural": "Romans", "gender": "masculine", "slug": "romans" }))
        .await
        .assert_successful_precognition();

    app.post("/item-types")
        .acting_as(&admin)
        .precognitive()
        .header("Precognition-Validate-Only", "singular,plural,gender,slug")
        .json(json!({ "singular": "", "plural": "Livres", "gender": "masculine", "slug": "livres", "properties": [] }))
        .await
        .assert_status(422)
        .assert_invalid_messages(&[("singular", "errors.required"), ("slug", "errors.slug_taken")])
        .assert_valid(&["properties"]);

    Ok(())
}

#[laravel::test]
async fn an_item_type_needs_valid_properties(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/item-types")
        .acting_as(&admin)
        .json(comic_books(json!([]), json!([])))
        .await
        .assert_invalid_messages(&[("properties", "errors.properties_required")]);

    let mut without_slugs = comic_books(json!([property("Pages", "")]), json!([]));
    without_slugs["slug"] = json!("");
    app.post("/item-types")
        .acting_as(&admin)
        .json(without_slugs)
        .await
        .assert_invalid_messages(&[("slug", "errors.required"), ("properties.0.slug", "errors.required")]);

    app.post("/item-types")
        .acting_as(&admin)
        .json(comic_books(
            json!([
                property("Pages", "pages"),
                property("Planches", "pages"),
                property("Tome", "Tome!"),
            ]),
            json!([]),
        ))
        .await
        .assert_invalid_messages(&[("properties.2.slug", "errors.slug_format")]);

    app.post("/item-types")
        .acting_as(&admin)
        .json(comic_books(
            json!([property("Pages", "pages"), property("Planches", "pages")]),
            json!([{ "title": [{ "property": "pages" }] }]),
        ))
        .await
        .assert_invalid_messages(&[("properties.1.slug", "errors.slug_taken")]);

    assert!(ItemType::ordered().await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn an_item_type_needs_a_valid_header(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let pages = json!([property("Pages", "pages")]);

    let mut without_header = comic_books(pages.clone(), json!([]));
    without_header.as_object_mut().expect("an object").remove("header");
    app.post("/item-types")
        .acting_as(&admin)
        .json(without_header)
        .await
        .assert_invalid_messages(&[("header", "errors.required")]);

    app.post("/item-types")
        .acting_as(&admin)
        .json(comic_books(pages.clone(), json!([])))
        .await
        .assert_invalid_messages(&[("header.templates", "errors.header_templates_required")]);

    app.post("/item-types")
        .acting_as(&admin)
        .json(comic_books(pages, json!([{ "title": [{ "property": "tome" }] }])))
        .await
        .assert_invalid_messages(&[("header.templates.0.title.0.property", "errors.invalid")]);

    assert!(ItemType::ordered().await?.is_empty());
    assert_eq!(ItemTypeProperty::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn administrators_rename_an_item_type(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let books = item_type("Livres", 0, &[]).await?;
    item_type("DVDs", 1, &[]).await?;
    let path = format!("/item-types/{}", books.id);

    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "singular": "Revue", "plural": "Revues", "gender": "feminine", "slug": "livres" }))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast.message", "item_types.saved")
        .flash("toast.params.name", "Revues");

    let renamed = ItemType::find_or_fail(books.id).await?;
    assert_eq!(
        (renamed.plural.as_str(), renamed.gender, renamed.slug.as_str()),
        ("Revues", Gender::Feminine, "livres")
    );

    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "singular": "Revue", "plural": "Revues", "gender": "feminine", "slug": "dvds" }))
        .await
        .assert_invalid_messages(&[("slug", "errors.slug_taken")]);

    Ok(())
}

#[laravel::test]
async fn administrators_change_the_properties_of_an_item_type(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let books = item_type("Livres", 0, &[("Auteur", "auteur"), ("Pages", "pages")]).await?;
    let pages = books
        .properties()
        .filter(ItemTypeProperty::label.eq("Pages"))
        .first_or_fail()
        .await?;

    app.put(format!("/item-types/{}/properties", books.id))
        .acting_as(&admin)
        .json(json!({ "properties": [
            { "id": pages.id, "label": "Nombre de pages", "slug": "pages", "kind": "number", "required": true },
            property("Année", "annee"),
        ] }))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast.message", "types.properties_saved")
        .flash("toast.params.name", "Livres");

    assert_eq!(
        labels(&books).await?,
        [
            ("Nombre de pages".into(), "pages".into()),
            ("Année".into(), "annee".into())
        ]
    );

    Ok(())
}

#[laravel::test]
async fn an_item_type_keeps_at_least_one_property_and_only_its_own(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let books = item_type("Livres", 0, &[("Auteur", "auteur")]).await?;
    let dvds = item_type("DVDs", 1, &[("Réalisateur", "realisateur")]).await?;
    let director = dvds.properties().first_or_fail().await?;
    let path = format!("/item-types/{}/properties", books.id);

    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "properties": [] }))
        .await
        .assert_invalid_messages(&[("properties", "errors.properties_required")]);

    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "properties": [
            { "id": director.id, "label": "Réalisateur", "slug": "realisateur", "kind": "text", "required": false },
        ] }))
        .await
        .assert_invalid(&["properties.0.id"]);

    assert_eq!(labels(&books).await?, [("Auteur".into(), "auteur".into())]);
    assert_eq!(labels(&dvds).await?, [("Réalisateur".into(), "realisateur".into())]);

    Ok(())
}

#[laravel::test]
async fn administrators_reorder_the_item_types(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let books = item_type("Livres", 0, &[]).await?;
    let dvds = item_type("DVDs", 1, &[]).await?;
    let figurines = item_type("Figurines", 2, &[]).await?;

    app.put("/item-types/order")
        .acting_as(&admin)
        .json(json!({ "ids": [figurines.id, books.id, dvds.id] }))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("ItemTypes/Index");

    let order: Vec<String> = ItemType::ordered()
        .await?
        .into_iter()
        .map(|item_type| item_type.plural)
        .collect();
    assert_eq!(order, ["Figurines", "Livres", "DVDs"]);

    Ok(())
}

#[laravel::test]
async fn deleting_an_item_type_deletes_its_properties(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let books = item_type("Livres", 0, &[("Auteur", "auteur"), ("Pages", "pages")]).await?;

    app.delete(format!("/item-types/{}", books.id))
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast.message", "item_types.deleted")
        .flash("toast.params.name", "Livres")
        .has_count("itemTypes", 0);

    app.assert_database_missing("item_type_properties", json!({ "item_type_id": books.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn property_slugs_are_unique_within_their_type_only(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let books = item_type("Livres", 0, &[("Année", "annee")]).await?;
    let dvds = item_type("DVDs", 1, &[("Réalisateur", "realisateur")]).await?;
    let director = dvds.properties().first_or_fail().await?;
    let year = books.properties().first_or_fail().await?;

    app.put(format!("/item-types/{}/properties", dvds.id))
        .acting_as(&admin)
        .json(json!({ "properties": [
            { "id": director.id, "label": "Réalisateur", "slug": "realisateur", "kind": "text", "required": false },
            property("Année", "annee"),
        ] }))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast.message", "types.properties_saved");

    app.put(format!("/item-types/{}/properties", books.id))
        .acting_as(&admin)
        .json(json!({ "properties": [
            property("Année d’édition", "annee"),
            { "id": year.id, "label": "Année originale", "slug": "annee-originale", "kind": "number", "required": true },
        ] }))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast.message", "types.properties_saved");

    assert_eq!(
        labels(&dvds).await?,
        [
            ("Réalisateur".into(), "realisateur".into()),
            ("Année".into(), "annee".into())
        ]
    );
    assert_eq!(
        labels(&books).await?,
        [
            ("Année d’édition".into(), "annee".into()),
            ("Année originale".into(), "annee-originale".into())
        ]
    );

    Ok(())
}

#[laravel::test]
async fn existing_properties_can_swap_their_slugs(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let books = item_type("Livres", 0, &[("Auteur", "auteur"), ("Illustrateur", "illustrateur")]).await?;
    let properties = books.properties().order_by(ItemTypeProperty::position).get().await?;

    app.put(format!("/item-types/{}/properties", books.id))
        .acting_as(&admin)
        .json(json!({ "properties": [
            { "id": properties[0].id, "label": "Auteur", "slug": "illustrateur", "kind": "text", "required": true },
            { "id": properties[1].id, "label": "Illustrateur", "slug": "auteur", "kind": "text", "required": true },
        ] }))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast.message", "types.properties_saved");

    assert_eq!(
        labels(&books).await?,
        [
            ("Auteur".into(), "illustrateur".into()),
            ("Illustrateur".into(), "auteur".into())
        ]
    );

    Ok(())
}

#[laravel::test]
async fn the_page_counts_the_items_of_each_type_and_property(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;
    let books = item_type("Livres", 0, &[("Auteur", "auteur"), ("Pages", "pages")]).await?;
    item_type("DVDs", 1, &[("Réalisateur", "realisateur")]).await?;
    let author = books
        .properties()
        .filter(ItemTypeProperty::slug.eq("auteur"))
        .first_or_fail()
        .await?;
    item_with_values(&admin, &books, &[&author]).await?;
    item_with_values(&user, &books, &[&author]).await?;
    item_with_values(&user, &books, &[]).await?;

    app.get("/item-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("itemTypes.0.items_count", 3)
        .equals("itemTypes.1.items_count", 0)
        .equals(&format!("propertyItemCounts.{}", author.id), 2)
        .has_count("propertyItemCounts", 1);

    Ok(())
}

#[laravel::test]
async fn a_property_that_items_use_keeps_its_kind_and_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;
    let books = item_type("Livres", 0, &[("Auteur", "auteur"), ("Pages", "pages")]).await?;
    let author = books
        .properties()
        .filter(ItemTypeProperty::slug.eq("auteur"))
        .first_or_fail()
        .await?;
    let pages = books
        .properties()
        .filter(ItemTypeProperty::slug.eq("pages"))
        .first_or_fail()
        .await?;
    item_with_values(&user, &books, &[&author]).await?;
    let path = format!("/item-types/{}/properties", books.id);
    let field = |property: &ItemTypeProperty, label: &str, kind: &str| json!({ "id": property.id, "label": label, "slug": property.slug, "kind": kind, "required": false });

    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "properties": [field(&pages, "Pages", "text")] }))
        .await
        .assert_invalid_messages(&[("properties", "errors.property_in_use")]);

    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "properties": [field(&author, "Auteur", "long_text"), field(&pages, "Pages", "text")] }))
        .await
        .assert_invalid_messages(&[("properties.0.kind", "errors.property_in_use")]);

    assert_eq!(
        labels(&books).await?,
        [("Auteur".into(), "auteur".into()), ("Pages".into(), "pages".into())]
    );

    // Renaming it, and deleting a property no item uses, stay allowed.
    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "properties": [field(&author, "Autrice", "text")] }))
        .await
        .assert_redirect_to("/item-types");
    assert_eq!(labels(&books).await?, [("Autrice".into(), "auteur".into())]);

    Ok(())
}

#[laravel::test]
async fn deleting_an_item_type_deletes_its_items_and_logs_their_number(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;
    let books = item_type("Livres", 0, &[("Auteur", "auteur")]).await?;
    let dvds = item_type("DVDs", 1, &[]).await?;
    item_with_values(&admin, &books, &[]).await?;
    item_with_values(&user, &books, &[]).await?;
    let kept = item_with_values(&user, &dvds, &[]).await?;

    app.delete(format!("/item-types/{}", books.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/item-types");

    let left: Vec<_> = Item::query().get().await?.into_iter().map(|item| item.id).collect();
    assert_eq!(left, [kept.id]);

    let deleted = Activity::query()
        .filter(Activity::log_name.eq(LogName::ItemTypes.as_str()))
        .filter(Activity::subject_type.eq("item_type"))
        .filter(Activity::event.eq("deleted"))
        .first_or_fail()
        .await?;
    assert_eq!(deleted.properties["items"], json!(2));
    // Rather than an entry for each item deleted with it.
    assert_eq!(
        Activity::query()
            .filter(Activity::log_name.eq(LogName::Items.as_str()))
            .filter(Activity::event.eq("deleted"))
            .count()
            .await?,
        0
    );

    Ok(())
}

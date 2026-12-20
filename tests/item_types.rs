use app::models::{Gender, ItemType, ItemTypeProperty, PropertyKind, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn item_type(plural: &str, position: i32, properties: &[(&str, &str)]) -> laravel::Result<ItemType> {
    let item_type = create!(ItemType {
        singular: plural.trim_end_matches('s'),
        plural,
        gender: Gender::Feminine,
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

fn invoice(properties: Value) -> Value {
    json!({
        "singular": "Note de frais",
        "plural": "Notes de frais",
        "gender": "feminine",
        "slug": "notes-de-frais",
        "properties": properties,
    })
}

fn property(label: &str, slug: &str) -> Value {
    json!({ "label": label, "slug": slug, "kind": "number", "required": true })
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
    item_type("Clients", 1, &[("Nom", "nom")]).await?;
    item_type("Factures", 0, &[("Numéro", "numero"), ("Montant", "montant")]).await?;

    app.get("/item-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("ItemTypes/Index")
        .has_count("itemTypes", 2)
        .equals("itemTypes.0.plural", "Factures")
        .equals("itemTypes.0.slug", "factures")
        .equals("itemTypes.0.properties.0.label", "Numéro")
        .equals("itemTypes.0.properties.0.slug", "numero")
        .equals("itemTypes.0.properties.1.label", "Montant")
        .equals("itemTypes.1.plural", "Clients");

    Ok(())
}

#[laravel::test]
async fn other_users_cannot_manage_item_types(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let factures = item_type("Factures", 0, &[("Numéro", "numero")]).await?;
    let path = format!("/item-types/{}", factures.id);

    app.get("/item-types").acting_as(&user).await.assert_forbidden();
    app.post("/item-types")
        .acting_as(&user)
        .json(invoice(json!([property("Montant", "montant")])))
        .await
        .assert_forbidden();
    app.put(&path)
        .acting_as(&user)
        .json(json!({ "singular": "Bill", "plural": "Bills", "gender": "masculine", "slug": "bills" }))
        .await
        .assert_forbidden();
    app.put(format!("{path}/properties"))
        .acting_as(&user)
        .json(json!({ "properties": [property("Montant", "montant")] }))
        .await
        .assert_forbidden();
    app.put("/item-types/order")
        .acting_as(&user)
        .json(json!({ "ids": [factures.id] }))
        .await
        .assert_forbidden();
    app.delete(&path).acting_as(&user).await.assert_forbidden();

    assert_eq!(ItemType::ordered().await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn administrators_create_an_item_type_with_its_properties(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    item_type("Factures", 4, &[]).await?;

    app.post("/item-types")
        .acting_as(&admin)
        .json(invoice(json!([
            property("Numéro", "numero"),
            property("Montant", "amount"),
        ])))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("ItemTypes/Index")
        .flash("toast.message", "item_types.created")
        .flash("toast.params.name", "Notes de frais");

    let created = ItemType::query()
        .filter(ItemType::plural.eq("Notes de frais"))
        .first_or_fail()
        .await?;
    assert_eq!(created.slug, "notes-de-frais");
    assert_eq!(created.position, 5);
    assert_eq!(
        labels(&created).await?,
        [("Numéro".into(), "numero".into()), ("Montant".into(), "amount".into())]
    );

    Ok(())
}

#[laravel::test]
async fn the_wizard_checks_the_name_before_the_properties(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    item_type("Factures", 0, &[]).await?;

    app.post("/item-types")
        .acting_as(&admin)
        .precognitive()
        .header("Precognition-Validate-Only", "singular,plural,gender,slug")
        .json(invoice(json!([])))
        .await
        .assert_successful_precognition();

    app.post("/item-types")
        .acting_as(&admin)
        .precognitive()
        .header("Precognition-Validate-Only", "singular,plural,gender,slug")
        .json(
            json!({ "singular": "", "plural": "Factures", "gender": "feminine", "slug": "factures", "properties": [] }),
        )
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
        .json(invoice(json!([])))
        .await
        .assert_invalid_messages(&[("properties", "errors.properties_required")]);

    let mut without_slugs = invoice(json!([property("Montant", "")]));
    without_slugs["slug"] = json!("");
    app.post("/item-types")
        .acting_as(&admin)
        .json(without_slugs)
        .await
        .assert_invalid_messages(&[("slug", "errors.required"), ("properties.0.slug", "errors.required")]);

    app.post("/item-types")
        .acting_as(&admin)
        .json(invoice(json!([
            property("Montant", "montant"),
            property("Total", "montant"),
            property("Taxes", "Taxes!"),
        ])))
        .await
        .assert_invalid_messages(&[("properties.2.slug", "errors.slug_format")]);

    app.post("/item-types")
        .acting_as(&admin)
        .json(invoice(json!([
            property("Montant", "montant"),
            property("Total", "montant"),
        ])))
        .await
        .assert_invalid_messages(&[("properties.1.slug", "errors.slug_taken")]);

    assert!(ItemType::ordered().await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn administrators_rename_an_item_type(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let factures = item_type("Factures", 0, &[]).await?;
    item_type("Clients", 1, &[]).await?;
    let path = format!("/item-types/{}", factures.id);

    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "singular": "Bill", "plural": "Bills", "gender": "masculine", "slug": "factures" }))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast.message", "item_types.saved")
        .flash("toast.params.name", "Bills");

    let renamed = ItemType::find_or_fail(factures.id).await?;
    assert_eq!(
        (renamed.plural.as_str(), renamed.gender, renamed.slug.as_str()),
        ("Bills", Gender::Masculine, "factures")
    );

    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "singular": "Bill", "plural": "Bills", "gender": "masculine", "slug": "clients" }))
        .await
        .assert_invalid_messages(&[("slug", "errors.slug_taken")]);

    Ok(())
}

#[laravel::test]
async fn administrators_change_the_properties_of_an_item_type(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let factures = item_type("Factures", 0, &[("Numéro", "numero"), ("Montant", "montant")]).await?;
    let montant = factures
        .properties()
        .filter(ItemTypeProperty::label.eq("Montant"))
        .first_or_fail()
        .await?;

    app.put(format!("/item-types/{}/properties", factures.id))
        .acting_as(&admin)
        .json(json!({ "properties": [
            { "id": montant.id, "label": "Total", "slug": "montant", "kind": "number", "required": true },
            property("Payée", "payee"),
        ] }))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast.message", "item_types.properties_saved")
        .flash("toast.params.name", "Factures");

    assert_eq!(
        labels(&factures).await?,
        [("Total".into(), "montant".into()), ("Payée".into(), "payee".into())]
    );

    Ok(())
}

#[laravel::test]
async fn an_item_type_keeps_at_least_one_property_and_only_its_own(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let factures = item_type("Factures", 0, &[("Numéro", "numero")]).await?;
    let clients = item_type("Clients", 1, &[("Nom", "nom")]).await?;
    let nom = clients.properties().first_or_fail().await?;
    let path = format!("/item-types/{}/properties", factures.id);

    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "properties": [] }))
        .await
        .assert_invalid_messages(&[("properties", "errors.properties_required")]);

    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "properties": [
            { "id": nom.id, "label": "Nom", "slug": "nom", "kind": "text", "required": false },
        ] }))
        .await
        .assert_invalid(&["properties.0.id"]);

    assert_eq!(labels(&factures).await?, [("Numéro".into(), "numero".into())]);
    assert_eq!(labels(&clients).await?, [("Nom".into(), "nom".into())]);

    Ok(())
}

#[laravel::test]
async fn administrators_reorder_the_item_types(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let factures = item_type("Factures", 0, &[]).await?;
    let clients = item_type("Clients", 1, &[]).await?;
    let projets = item_type("Projets", 2, &[]).await?;

    app.put("/item-types/order")
        .acting_as(&admin)
        .json(json!({ "ids": [projets.id, factures.id, clients.id] }))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("ItemTypes/Index");

    let order: Vec<String> = ItemType::ordered()
        .await?
        .into_iter()
        .map(|item_type| item_type.plural)
        .collect();
    assert_eq!(order, ["Projets", "Factures", "Clients"]);

    Ok(())
}

#[laravel::test]
async fn deleting_an_item_type_deletes_its_properties(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let factures = item_type("Factures", 0, &[("Numéro", "numero"), ("Montant", "montant")]).await?;

    app.delete(format!("/item-types/{}", factures.id))
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast.message", "item_types.deleted")
        .flash("toast.params.name", "Factures")
        .has_count("itemTypes", 0);

    app.assert_database_missing("item_type_properties", json!({ "item_type_id": factures.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn property_slugs_are_unique_within_their_type_only(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let factures = item_type("Factures", 0, &[("Montant", "montant")]).await?;
    let clients = item_type("Clients", 1, &[("Nom", "nom")]).await?;
    let nom = clients.properties().first_or_fail().await?;
    let montant = factures.properties().first_or_fail().await?;

    app.put(format!("/item-types/{}/properties", clients.id))
        .acting_as(&admin)
        .json(json!({ "properties": [
            { "id": nom.id, "label": "Nom", "slug": "nom", "kind": "text", "required": false },
            property("Montant", "montant"),
        ] }))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast.message", "item_types.properties_saved");

    app.put(format!("/item-types/{}/properties", factures.id))
        .acting_as(&admin)
        .json(json!({ "properties": [
            property("Ancien montant", "montant"),
            { "id": montant.id, "label": "Total", "slug": "total", "kind": "number", "required": true },
        ] }))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast.message", "item_types.properties_saved");

    assert_eq!(
        labels(&clients).await?,
        [("Nom".into(), "nom".into()), ("Montant".into(), "montant".into())]
    );
    assert_eq!(
        labels(&factures).await?,
        [
            ("Ancien montant".into(), "montant".into()),
            ("Total".into(), "total".into())
        ]
    );

    Ok(())
}

#[laravel::test]
async fn existing_properties_can_swap_their_slugs(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let factures = item_type("Factures", 0, &[("Montant", "montant"), ("Total", "total")]).await?;
    let properties = factures.properties().order_by(ItemTypeProperty::position).get().await?;

    app.put(format!("/item-types/{}/properties", factures.id))
        .acting_as(&admin)
        .json(json!({ "properties": [
            { "id": properties[0].id, "label": "Montant", "slug": "total", "kind": "number", "required": true },
            { "id": properties[1].id, "label": "Total", "slug": "montant", "kind": "number", "required": true },
        ] }))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast.message", "item_types.properties_saved");

    assert_eq!(
        labels(&factures).await?,
        [("Montant".into(), "total".into()), ("Total".into(), "montant".into())]
    );

    Ok(())
}

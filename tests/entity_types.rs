use std::collections::BTreeMap;

use app::models::{EntityType, EntityTypeLayout, EntityTypeProperty, Gender, ItemType, PropertyKind, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Authors with a property of every kind: `nom` (required) and `nationalite` are text, `naissance` a number,
/// `biographie` a long text and `vivant` a boolean.
async fn authors() -> laravel::Result<EntityType> {
    let authors = create!(EntityType::factory() { singular: "Auteur", plural: "Auteurs", slug: "auteurs" }).await?;

    let properties = [
        ("Nom", "nom", PropertyKind::Text, true),
        ("Nationalité", "nationalite", PropertyKind::Text, false),
        ("Naissance", "naissance", PropertyKind::Number, false),
        ("Biographie", "biographie", PropertyKind::LongText, false),
        ("Vivant", "vivant", PropertyKind::Boolean, false),
    ];
    for (position, (label, slug, kind, required)) in (0..).zip(properties) {
        create!(authors.properties() { label, slug, kind, required, position }).await?;
    }

    Ok(authors)
}

async fn publishers() -> laravel::Result<EntityType> {
    let publishers =
        create!(EntityType::factory() { singular: "Éditeur", plural: "Éditeurs", slug: "editeurs", position: 1 })
            .await?;
    create!(publishers.properties() {
        label: "Ville",
        slug: "ville",
        kind: PropertyKind::Text,
        required: false,
        position: 0,
    })
    .await?;

    Ok(publishers)
}

/// A new type as the wizard sends it.
fn new_authors() -> Value {
    json!({
        "singular": "Autrice",
        "plural": "Autrices",
        "gender": "feminine",
        "slug": "autrices",
        "properties": [
            { "label": "Nom", "slug": "nom", "kind": "text", "required": true },
            { "label": "Naissance", "slug": "naissance", "kind": "number", "required": false },
            { "label": "Biographie", "slug": "biographie", "kind": "long_text", "required": false },
        ],
        "header": { "subtitle_position": "below", "templates": [
            { "title": [{ "property": "nom" }], "subtitle": [{ "property": "naissance", "prefix": "(", "suffix": ")" }] },
        ] },
        "layout": { "list": ["biographie", "naissance"] },
    })
}

async fn properties(entity_type: &EntityType) -> laravel::Result<Vec<EntityTypeProperty>> {
    entity_type
        .properties()
        .order_by(EntityTypeProperty::position)
        .get()
        .await
}

async fn slugs(entity_type: &EntityType) -> laravel::Result<Vec<String>> {
    Ok(properties(entity_type)
        .await?
        .into_iter()
        .map(|property| property.slug)
        .collect())
}

/// The layout showing the properties with these slugs, by id.
async fn layout(entity_type: &EntityType, slugs: &[&str]) -> laravel::Result<EntityTypeLayout> {
    let properties = properties(entity_type).await?;

    Ok(EntityTypeLayout {
        list: slugs
            .iter()
            .map(|slug| {
                properties
                    .iter()
                    .find(|property| property.slug == *slug)
                    .expect("a property")
                    .id
            })
            .collect(),
        fields: BTreeMap::new(),
    })
}

async fn reloaded(entity_type: &EntityType) -> laravel::Result<EntityType> {
    EntityType::find_or_fail(entity_type.id).await
}

/// The type's properties as the Properties dialog sends them, through `edit`, which may change each one or drop it.
async fn fields(entity_type: &EntityType, edit: impl Fn(Value) -> Option<Value>) -> laravel::Result<Value> {
    let fields: Vec<Value> = properties(entity_type)
        .await?
        .iter()
        .map(|property| {
            json!({
                "id": property.id,
                "label": property.label,
                "slug": property.slug,
                "kind": property.kind,
                "required": property.required,
            })
        })
        .filter_map(edit)
        .collect();

    Ok(json!({ "properties": fields }))
}

#[laravel::test]
async fn administrators_see_the_entity_types_in_their_order(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    publishers().await?;
    authors().await?;

    app.get("/entity-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("EntityTypes/Index")
        .has_count("entityTypes", 2)
        .equals("entityTypes.0.plural", "Auteurs")
        .equals("entityTypes.0.slug", "auteurs")
        .equals("entityTypes.0.layout", Value::Null)
        .has_count("entityTypes.0.properties", 5)
        .equals("entityTypes.0.properties.1.slug", "nationalite")
        .equals("entityTypes.1.plural", "Éditeurs");

    Ok(())
}

#[laravel::test]
async fn other_users_cannot_manage_entity_types(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let authors = authors().await?;
    let path = format!("/entity-types/{}", authors.id);

    app.get("/entity-types").acting_as(&user).await.assert_forbidden();
    app.post("/entity-types")
        .acting_as(&user)
        .json(new_authors())
        .await
        .assert_forbidden();
    app.put("/entity-types/order")
        .acting_as(&user)
        .json(json!({ "ids": [authors.id] }))
        .await
        .assert_forbidden();
    app.put(&path)
        .acting_as(&user)
        .json(json!({ "singular": "Poète", "plural": "Poètes", "gender": "masculine", "slug": "poetes" }))
        .await
        .assert_forbidden();
    app.put(format!("{path}/properties"))
        .acting_as(&user)
        .json(fields(&authors, Some).await?)
        .await
        .assert_forbidden();
    app.put(format!("{path}/header"))
        .acting_as(&user)
        .json(json!({ "header": { "subtitle_position": "above", "templates": [] } }))
        .await
        .assert_forbidden();
    app.put(format!("{path}/layout"))
        .acting_as(&user)
        .json(json!({ "layout": { "list": ["nom"] } }))
        .await
        .assert_forbidden();
    app.delete(&path).acting_as(&user).await.assert_forbidden();

    let unchanged = reloaded(&authors).await?;
    assert_eq!(unchanged.plural, "Auteurs");
    assert_eq!(unchanged.layout, None);

    Ok(())
}

#[laravel::test]
async fn administrators_create_an_entity_type_in_one_go(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    publishers().await?;
    // Item types have their own addresses, so they may share a slug with entity types.
    create!(ItemType::factory() { slug: "autrices" }).await?;

    app.post("/entity-types")
        .acting_as(&admin)
        .json(new_authors())
        .follow_redirects()
        .await
        .assert_inertia()
        .component("EntityTypes/Index")
        .flash("toast.message", "entity_types.created")
        .flash("toast.params.name", "Autrices");

    let created = EntityType::query()
        .filter(EntityType::slug.eq("autrices"))
        .first_or_fail()
        .await?;
    assert_eq!((created.position, created.gender), (2, Gender::Feminine));
    assert_eq!(slugs(&created).await?, ["nom", "naissance", "biographie"]);
    assert_eq!(created.header.templates[0].subtitle[0].prefix, "(");
    assert_eq!(
        created.layout,
        Some(layout(&created, &["biographie", "naissance"]).await?)
    );

    let properties = properties(&created).await?;
    app.get("/entity-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals(
            "entityTypes.1.layout",
            json!({ "list": [properties[2].id, properties[1].id], "fields": {} }),
        );

    Ok(())
}

#[laravel::test]
async fn a_type_created_without_placing_a_property_has_no_layout(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let mut untouched = new_authors();
    untouched["layout"] = json!({ "list": [] });
    let mut without = new_authors();
    without["slug"] = json!("romancieres");
    without.as_object_mut().unwrap().remove("layout");

    for body in [untouched, without] {
        app.post("/entity-types")
            .acting_as(&admin)
            .json(&body)
            .await
            .assert_redirect_to("/entity-types");
        app.assert_database_has("entity_types", json!({ "slug": body["slug"], "layout": null }))
            .await;
    }

    Ok(())
}

#[laravel::test]
async fn the_wizard_checks_the_name_before_the_properties(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    authors().await?;

    app.post("/entity-types")
        .acting_as(&admin)
        .precognitive()
        .header("Precognition-Validate-Only", "singular,plural,gender,slug")
        .json(json!({ "singular": "Lieu", "plural": "Lieux", "gender": "masculine", "slug": "lieux" }))
        .await
        .assert_successful_precognition();

    app.post("/entity-types")
        .acting_as(&admin)
        .precognitive()
        .header("Precognition-Validate-Only", "singular,plural,gender,slug")
        .json(json!({ "singular": "", "plural": "Auteurs", "gender": "masculine", "slug": "auteurs" }))
        .await
        .assert_status(422)
        .assert_invalid_messages(&[("singular", "errors.required"), ("slug", "errors.slug_taken")])
        .assert_valid(&["properties"]);

    Ok(())
}

#[laravel::test]
async fn an_invalid_entity_type_is_refused(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let with = |key: &str, value: Value| {
        let mut form = new_authors();
        form[key] = value;
        form
    };
    let name = json!({ "label": "Nom", "slug": "nom", "kind": "text", "required": true });

    let refused = [
        (with("slug", json!("Les auteurs")), "slug", "errors.slug_format"),
        (
            with("properties", json!([])),
            "properties",
            "errors.properties_required",
        ),
        (
            with("properties", json!([name, name])),
            "properties.1.slug",
            "errors.slug_taken",
        ),
        (
            with("header", json!({ "subtitle_position": "below", "templates": [] })),
            "header.templates",
            "errors.header_templates_required",
        ),
        (
            with("layout", json!({ "list": ["editeur"] })),
            "layout.list.0",
            "errors.invalid",
        ),
        (
            with("layout", json!({ "list": ["nom", "naissance", "nom"] })),
            "layout.list.2",
            "errors.layout_property_twice",
        ),
        (
            with("layout", json!({ "list": vec!["nom"; 101] })),
            "layout.list",
            "errors.invalid",
        ),
    ];
    for (form, field, message) in refused {
        // A duplicate slug is only found once the header and the layout resolve, so those stay out of its way.
        let mut form = form;
        if field == "properties.1.slug" {
            form["header"]["templates"][0]["subtitle"] = json!([]);
            form["layout"] = json!({ "list": [] });
        }
        app.post("/entity-types")
            .acting_as(&admin)
            .json(form)
            .await
            .assert_invalid_messages(&[(field, message)]);
    }

    assert_eq!(EntityType::query().count().await?, 0);
    assert_eq!(EntityTypeProperty::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn administrators_rename_an_entity_type(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = authors().await?;
    publishers().await?;
    let path = format!("/entity-types/{}", authors.id);

    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "singular": "Autrice", "plural": "Autrices", "gender": "feminine", "slug": "auteurs" }))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast.message", "entity_types.saved")
        .flash("toast.params.name", "Autrices");
    assert_eq!(reloaded(&authors).await?.plural, "Autrices");

    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "singular": "Autrice", "plural": "Autrices", "gender": "feminine", "slug": "editeurs" }))
        .await
        .assert_invalid_messages(&[("slug", "errors.slug_taken")]);

    Ok(())
}

#[laravel::test]
async fn administrators_change_the_properties_of_an_entity_type(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = authors().await?;
    let path = format!("/entity-types/{}/properties", authors.id);
    let city = publishers().await?.properties().first_or_fail().await?;

    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "properties": [] }))
        .await
        .assert_invalid_messages(&[("properties", "errors.properties_required")]);
    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "properties": [
            { "id": city.id, "label": "Ville", "slug": "ville", "kind": "text", "required": false },
        ] }))
        .await
        .assert_invalid_messages(&[("properties.0.id", "errors.invalid")]);
    assert_eq!(slugs(&authors).await?.len(), 5);

    // Two properties swap their slugs in one save, one is deleted and another takes its slug.
    let mut form = fields(&authors, |mut field| {
        match field["slug"].as_str() {
            Some("nom") => field["slug"] = json!("nationalite"),
            Some("nationalite") => field["slug"] = json!("nom"),
            Some("vivant") => return None,
            _ => {}
        }
        Some(field)
    })
    .await?;
    let added = json!({ "label": "Vivante", "slug": "vivant", "kind": "text", "required": false });
    form["properties"].as_array_mut().expect("a list").insert(0, added);
    app.put(&path)
        .acting_as(&admin)
        .json(form)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast.message", "types.properties_saved")
        .flash("toast.params.name", "Auteurs");
    assert_eq!(
        slugs(&authors).await?,
        ["vivant", "nationalite", "nom", "naissance", "biographie"]
    );

    Ok(())
}

#[laravel::test]
async fn administrators_change_the_header_of_an_entity_type(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = authors().await?;
    let path = format!("/entity-types/{}/header", authors.id);
    let header = |title: &str| {
        json!({ "header": { "subtitle_position": "above", "templates": [
            { "title": [{ "property": title }], "subtitle": [{ "property": "naissance", "prefix": " (", "suffix": ") ", "secondary": true }] },
        ] } })
    };

    app.put(&path)
        .acting_as(&admin)
        .json(header("biographie"))
        .await
        .assert_invalid_messages(&[("header.templates.0.title.0.property", "errors.invalid")]);

    app.put(&path)
        .acting_as(&admin)
        .json(header("nom"))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast.message", "types.header_saved")
        .flash("toast.params.name", "Auteurs")
        .equals("entityTypes.0.header.subtitle_position", "above")
        .equals("entityTypes.0.header.templates.0.subtitle.0.prefix", " (")
        .equals("entityTypes.0.header.templates.0.subtitle.0.secondary", true)
        .equals("entityTypes.0.header.templates.0.title.0.secondary", false);

    Ok(())
}

#[laravel::test]
async fn administrators_change_the_layout_of_an_entity_type(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = authors().await?;
    let path = format!("/entity-types/{}/layout", authors.id);

    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "layout": { "list": ["biographie", "vivant", "naissance"] } }))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("EntityTypes/Index")
        .flash("toast.message", "types.layout_saved")
        .flash("toast.params.name", "Auteurs")
        .has_count("entityTypes.0.layout.list", 3);
    let placed = Some(layout(&authors, &["biographie", "vivant", "naissance"]).await?);
    assert_eq!(reloaded(&authors).await?.layout, placed);

    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "layout": { "list": ["nom", "ville", "nom"] } }))
        .await
        .assert_invalid_messages(&[
            ("layout.list.1", "errors.invalid"),
            ("layout.list.2", "errors.layout_property_twice"),
        ]);
    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "layout": { "list": vec!["nom"; 101] } }))
        .await
        .assert_invalid_messages(&[("layout.list", "errors.invalid")]);
    for missing in [json!({}), json!({ "layout": {} })] {
        app.put(&path)
            .acting_as(&admin)
            .json(missing)
            .await
            .assert_invalid_messages(&[("layout", "errors.required")]);
    }
    assert_eq!(reloaded(&authors).await?.layout, placed);

    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "layout": { "list": [] } }))
        .await
        .assert_redirect_to("/entity-types");
    assert_eq!(reloaded(&authors).await?.layout, None);
    app.assert_database_has("entity_types", json!({ "id": authors.id, "layout": null }))
        .await;

    Ok(())
}

#[laravel::test]
async fn the_header_and_the_layout_keep_in_step_with_the_properties(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let mut authors = authors().await?;
    let path = format!("/entity-types/{}/properties", authors.id);
    app.put(format!("/entity-types/{}/header", authors.id))
        .acting_as(&admin)
        .json(json!({ "header": { "subtitle_position": "below", "templates": [
            { "title": [{ "property": "nom" }], "subtitle": [{ "property": "naissance" }] },
        ] } }))
        .await
        .assert_redirect_to("/entity-types");
    let placed = Some(layout(&authors, &["naissance", "biographie"]).await?);
    update!(authors { layout: placed }).await?;

    app.put(&path)
        .acting_as(&admin)
        .json(fields(&authors, |field| (field["slug"] != "nom").then_some(field)).await?)
        .await
        .assert_invalid_messages(&[("properties", "errors.header_title_emptied")]);

    let without_birth = fields(&authors, |field| (field["slug"] != "naissance").then_some(field)).await?;
    app.put(&path)
        .acting_as(&admin)
        .json(without_birth)
        .await
        .assert_redirect_to("/entity-types");
    let saved = reloaded(&authors).await?;
    assert_eq!(saved.header.templates[0].subtitle, []);
    assert_eq!(saved.layout, Some(layout(&authors, &["biographie"]).await?));

    let without_biography = fields(&authors, |field| (field["slug"] != "biographie").then_some(field)).await?;
    app.put(&path)
        .acting_as(&admin)
        .json(without_biography)
        .await
        .assert_redirect_to("/entity-types");
    assert_eq!(reloaded(&authors).await?.layout, None);

    Ok(())
}

#[laravel::test]
async fn administrators_reorder_the_entity_types(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = authors().await?;
    let publishers = publishers().await?;

    app.put("/entity-types/order")
        .acting_as(&admin)
        .json(json!({ "ids": [publishers.id, authors.id] }))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("EntityTypes/Index")
        .equals("entityTypes.0.plural", "Éditeurs")
        .equals("entityTypes.1.plural", "Auteurs");

    Ok(())
}

#[laravel::test]
async fn deleting_an_entity_type_deletes_its_properties(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = authors().await?;
    publishers().await?;

    app.delete(format!("/entity-types/{}", authors.id))
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast.message", "entity_types.deleted")
        .flash("toast.params.name", "Auteurs")
        .has_count("entityTypes", 1);

    assert_eq!(EntityTypeProperty::query().count().await?, 1);

    Ok(())
}

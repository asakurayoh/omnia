use app::models::{ItemType, ItemTypeLayout, ItemTypeProperty, PropertyKind, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Books with a property of every kind: `titre` (required) and `editeur` are text, `annee` a number, `resume` a long
/// text and `lu` a boolean.
async fn books() -> laravel::Result<ItemType> {
    let books = create!(ItemType::factory() { singular: "Livre", plural: "Livres", slug: "livres" }).await?;

    let properties = [
        ("Titre", "titre", PropertyKind::Text, true),
        ("Éditeur", "editeur", PropertyKind::Text, false),
        ("Année", "annee", PropertyKind::Number, false),
        ("Résumé", "resume", PropertyKind::LongText, false),
        ("Lu", "lu", PropertyKind::Boolean, false),
    ];
    for (position, (label, slug, kind, required)) in (0..).zip(properties) {
        create!(books.properties() { label, slug, kind, required, position }).await?;
    }

    Ok(books)
}

/// The ids of the type's properties with these slugs, in their order.
async fn ids(item_type: &ItemType, slugs: &[&str]) -> laravel::Result<Vec<String>> {
    let properties = item_type.properties().get().await?;

    Ok(slugs
        .iter()
        .map(|slug| {
            properties
                .iter()
                .find(|property| property.slug == *slug)
                .expect("a property")
                .id
                .to_string()
        })
        .collect())
}

/// The layout with these slugs in each area, by id.
async fn layout(item_type: &ItemType, left: &[&str], right: &[&str], wide: &[&str]) -> laravel::Result<ItemTypeLayout> {
    Ok(serde_json::from_value(json!({
        "left": ids(item_type, left).await?,
        "right": ids(item_type, right).await?,
        "wide": ids(item_type, wide).await?,
    }))?)
}

async fn place(item_type: &mut ItemType, left: &[&str], right: &[&str], wide: &[&str]) -> laravel::Result<()> {
    let layout = Some(layout(item_type, left, right, wide).await?);
    update!(item_type { layout }).await?;

    Ok(())
}

async fn reloaded(item_type: &ItemType) -> laravel::Result<Option<ItemTypeLayout>> {
    Ok(ItemType::find_or_fail(item_type.id).await?.layout)
}

/// The type's properties as the Properties dialog sends them, through `edit`, which may change each one or drop it,
/// then `added`.
async fn fields(
    item_type: &ItemType,
    edit: impl Fn(Value) -> Option<Value>,
    added: &[Value],
) -> laravel::Result<Value> {
    let properties = item_type
        .properties()
        .order_by(ItemTypeProperty::position)
        .get()
        .await?;
    let mut fields: Vec<Value> = properties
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
    fields.extend_from_slice(added);

    Ok(json!({ "properties": fields }))
}

fn new_item_type(layout: Option<Value>) -> Value {
    let mut form = json!({
        "singular": "Livre",
        "plural": "Livres",
        "gender": "masculine",
        "slug": "livres",
        "properties": [
            { "label": "Titre", "slug": "titre", "kind": "text", "required": true },
            { "label": "Éditeur", "slug": "editeur", "kind": "text", "required": false },
            { "label": "Résumé", "slug": "resume", "kind": "long_text", "required": false },
            { "label": "Lu", "slug": "lu", "kind": "boolean", "required": false },
        ],
        "header": { "subtitle_position": "below", "templates": [{ "title": [{ "property": "titre" }] }] },
    });
    if let Some(layout) = layout {
        form["layout"] = layout;
    }

    form
}

async fn created() -> laravel::Result<ItemType> {
    Ok(ItemType::first_where(ItemType::slug.eq("livres"))
        .await?
        .expect("the type"))
}

#[laravel::test]
async fn a_new_type_is_created_with_its_layout(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/item-types")
        .acting_as(&admin)
        .json(new_item_type(Some(
            json!({ "left": ["editeur"], "right": ["lu"], "wide": ["resume"] }),
        )))
        .await
        .assert_redirect_to("/item-types");

    let books = created().await?;
    assert_eq!(
        books.layout,
        Some(layout(&books, &["editeur"], &["lu"], &["resume"]).await?)
    );

    let [editeur] = ids(&books, &["editeur"]).await?.try_into().expect("one id");
    app.get("/item-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("itemTypes.0.layout.left", json!([editeur]))
        .has_count("itemTypes.0.layout.wide", 1);

    Ok(())
}

#[laravel::test]
async fn a_type_with_nothing_placed_has_no_layout(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/item-types")
        .acting_as(&admin)
        .json(new_item_type(Some(json!({ "left": [], "right": [], "wide": [] }))))
        .await
        .assert_redirect_to("/item-types");
    let books = created().await?;
    assert_eq!(books.layout, None);

    app.get("/item-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("itemTypes.0.layout", Value::Null);

    books.delete().await?;
    app.post("/item-types")
        .acting_as(&admin)
        .json(new_item_type(None))
        .await
        .assert_redirect_to("/item-types");
    assert_eq!(created().await?.layout, None);

    Ok(())
}

#[laravel::test]
async fn creating_a_type_refuses_a_layout_naming_another_property(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/item-types")
        .acting_as(&admin)
        .json(new_item_type(Some(
            json!({ "left": ["editeur", "auteur"], "right": ["editeur"] }),
        )))
        .await
        .assert_invalid_messages(&[
            ("layout.left.1", "errors.invalid"),
            ("layout.right.0", "errors.layout_property_twice"),
        ]);

    assert_eq!(ItemType::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn administrators_change_the_layout_of_an_item_type(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let books = books().await?;

    app.put(format!("/item-types/{}/layout", books.id))
        .acting_as(&admin)
        .json(json!({ "layout": { "left": ["editeur", "titre"], "right": ["lu"], "wide": ["resume"] } }))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("ItemTypes/Index")
        .flash("toast.message", "item_types.layout_saved")
        .flash("toast.params.name", "Livres")
        .has_count("itemTypes.0.layout.left", 2);

    assert_eq!(
        reloaded(&books).await?,
        Some(layout(&books, &["editeur", "titre"], &["lu"], &["resume"]).await?)
    );

    app.put(format!("/item-types/{}/layout", books.id))
        .acting_as(&admin)
        .json(json!({ "layout": { "left": [], "right": [], "wide": [] } }))
        .await
        .assert_redirect_to("/item-types");
    assert_eq!(reloaded(&books).await?, None);

    Ok(())
}

#[laravel::test]
async fn the_layout_places_properties_of_its_type_once(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let mut books = books().await?;
    place(&mut books, &["editeur"], &[], &[]).await?;
    let dvds = create!(ItemType::factory() { slug: "dvds", position: 1 }).await?;
    create!(dvds.properties() {
        label: "Réalisateur",
        slug: "realisateur",
        kind: PropertyKind::Text,
        required: false,
        position: 0,
    })
    .await?;
    let path = format!("/item-types/{}/layout", books.id);

    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "layout": {
            "left": ["titre", "inconnu", "titre"],
            "right": ["realisateur", "lu"],
            "wide": ["lu"],
        } }))
        .await
        .assert_invalid_messages(&[
            ("layout.left.1", "errors.invalid"),
            ("layout.left.2", "errors.layout_property_twice"),
            ("layout.right.0", "errors.invalid"),
            ("layout.wide.0", "errors.layout_property_twice"),
        ]);

    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "layout": { "left": vec!["titre"; 101] } }))
        .await
        .assert_invalid_messages(&[("layout.left", "errors.invalid")]);

    for body in [json!({}), json!({ "layout": {} })] {
        app.put(&path)
            .acting_as(&admin)
            .json(body)
            .await
            .assert_invalid_messages(&[("layout", "errors.required")]);
    }

    assert_eq!(
        reloaded(&books).await?,
        Some(layout(&books, &["editeur"], &[], &[]).await?)
    );

    Ok(())
}

#[laravel::test]
async fn only_administrators_change_a_layout(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let books = books().await?;

    app.put(format!("/item-types/{}/layout", books.id))
        .acting_as(&user)
        .json(json!({ "layout": { "left": ["titre"] } }))
        .await
        .assert_forbidden();

    assert_eq!(reloaded(&books).await?, None);

    Ok(())
}

#[laravel::test]
async fn the_layout_keeps_in_step_with_the_properties(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let mut books = books().await?;
    place(&mut books, &["editeur", "annee"], &["lu"], &["resume"]).await?;
    let path = format!("/item-types/{}/properties", books.id);
    let before = reloaded(&books).await?;

    // A renamed slug, a kind changed and a new property leave the layout as it is.
    let renamed_and_rekinded = |mut field: Value| {
        if field["slug"] == "editeur" {
            field["slug"] = json!("maison");
        }
        if field["slug"] == "resume" {
            field["kind"] = json!("text");
        }
        Some(field)
    };
    let pages = json!({ "label": "Pages", "slug": "pages", "kind": "number", "required": false });
    app.put(&path)
        .acting_as(&admin)
        .json(fields(&books, renamed_and_rekinded, &[pages]).await?)
        .await
        .assert_redirect_to("/item-types");
    assert_eq!(reloaded(&books).await?, before);

    // A deleted property leaves it.
    app.put(&path)
        .acting_as(&admin)
        .json(fields(&books, |field| (field["slug"] != "annee").then_some(field), &[]).await?)
        .await
        .assert_redirect_to("/item-types");
    assert_eq!(
        reloaded(&books).await?,
        Some(layout(&books, &["maison"], &["lu"], &["resume"]).await?)
    );

    // Deleting every placed property leaves nothing placed.
    let placed = ["maison", "lu", "resume"];
    app.put(&path)
        .acting_as(&admin)
        .json(
            fields(
                &books,
                |field| (!placed.iter().any(|slug| field["slug"] == *slug)).then_some(field),
                &[],
            )
            .await?,
        )
        .await
        .assert_redirect_to("/item-types");
    assert_eq!(reloaded(&books).await?, None);

    Ok(())
}

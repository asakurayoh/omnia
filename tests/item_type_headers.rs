use app::models::{
    Header, HeaderEntry, HeaderTemplate, ItemType, ItemTypeProperty, PropertyKind, SubtitlePosition, User,
};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Books with a property of every kind: `titre` (required) and `auteur` are text, `annee` a number, `resume` a long
/// text and `lu` a boolean.
async fn books() -> laravel::Result<ItemType> {
    let books = create!(ItemType::factory() { singular: "Livre", plural: "Livres", slug: "livres" }).await?;

    let properties = [
        ("Titre", "titre", PropertyKind::Text, true),
        ("Auteur", "auteur", PropertyKind::Text, false),
        ("Année", "annee", PropertyKind::Number, false),
        ("Résumé", "resume", PropertyKind::LongText, false),
        ("Lu", "lu", PropertyKind::Boolean, false),
    ];
    for (position, (label, slug, kind, required)) in (0..).zip(properties) {
        create!(books.properties() { label, slug, kind, required, position }).await?;
    }

    Ok(books)
}

/// The templates, each a title and a subtitle of property slugs, without affixes.
async fn templates(item_type: &ItemType, templates: &[(&[&str], &[&str])]) -> laravel::Result<Vec<HeaderTemplate>> {
    let properties = item_type.properties().get().await?;
    let zone = |slugs: &[&str]| -> Vec<HeaderEntry> {
        slugs
            .iter()
            .map(|slug| HeaderEntry {
                property: properties
                    .iter()
                    .find(|property| property.slug == *slug)
                    .expect("a property")
                    .id,
                prefix: String::new(),
                suffix: String::new(),
                secondary: false,
                fields: vec![],
            })
            .collect()
    };

    Ok(templates
        .iter()
        .map(|(title, subtitle)| HeaderTemplate {
            title: zone(title),
            subtitle: zone(subtitle),
        })
        .collect())
}

async fn show(item_type: &mut ItemType, shown: &[(&[&str], &[&str])]) -> laravel::Result<()> {
    let header = Header {
        subtitle_position: SubtitlePosition::Below,
        templates: templates(item_type, shown).await?,
    };
    update!(item_type { header }).await?;

    Ok(())
}

async fn reloaded(item_type: &ItemType) -> laravel::Result<Header> {
    Ok(ItemType::find_or_fail(item_type.id).await?.header)
}

fn header(templates: Value) -> Value {
    json!({ "header": { "subtitle_position": "below", "templates": templates } })
}

fn zone(slugs: &[&str]) -> Value {
    slugs
        .iter()
        .map(|slug| json!({ "property": slug, "prefix": "", "suffix": "" }))
        .collect()
}

/// The type's properties as the Properties dialog sends them, through `edit`, which may change each one or drop it.
async fn fields(item_type: &ItemType, edit: impl Fn(Value) -> Option<Value>) -> laravel::Result<Value> {
    let properties = item_type
        .properties()
        .order_by(ItemTypeProperty::position)
        .get()
        .await?;
    let fields: Vec<Value> = properties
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

fn without(slug: &str) -> impl Fn(Value) -> Option<Value> {
    move |field| (field["slug"] != slug).then_some(field)
}

fn changing(slug: &str, key: &str, value: &str) -> impl Fn(Value) -> Option<Value> {
    move |mut field| {
        if field["slug"] == slug {
            field[key] = json!(value);
        }
        Some(field)
    }
}

#[laravel::test]
async fn administrators_change_the_header_of_an_item_type(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let books = books().await?;

    app.put(format!("/item-types/{}/header", books.id))
        .acting_as(&admin)
        .json(json!({ "header": {
            "subtitle_position": "above",
            "templates": [
                {
                    "title": zone(&["titre"]),
                    "subtitle": [
                        { "property": "auteur", "prefix": "", "suffix": "," },
                        { "property": "annee", "prefix": " (", "suffix": ") ", "secondary": true },
                    ],
                },
                { "title": [{ "property": "titre" }] },
            ],
        } }))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("ItemTypes/Index")
        .flash("toast.message", "types.header_saved")
        .flash("toast.params.name", "Livres")
        .equals("itemTypes.0.header.subtitle_position", "above")
        .has_count("itemTypes.0.header.templates", 2)
        .equals("itemTypes.0.header.templates.0.subtitle.1.prefix", " (")
        .equals("itemTypes.0.header.templates.0.subtitle.1.suffix", ") ")
        .equals("itemTypes.0.header.templates.0.subtitle.1.secondary", true)
        .equals("itemTypes.0.header.templates.0.title.0.secondary", false)
        .equals("itemTypes.0.header.templates.1.subtitle", json!([]));

    let mut expected = templates(&books, &[(&["titre"], &["auteur", "annee"]), (&["titre"], &[])]).await?;
    expected[0].subtitle[0].suffix = ",".into();
    expected[0].subtitle[1].prefix = " (".into();
    expected[0].subtitle[1].suffix = ") ".into();
    expected[0].subtitle[1].secondary = true;
    let saved = reloaded(&books).await?;
    assert_eq!(saved.subtitle_position, SubtitlePosition::Above);
    assert_eq!(saved.templates, expected);

    let title = books
        .properties()
        .filter(ItemTypeProperty::slug.eq("titre"))
        .first_or_fail()
        .await?;
    app.get("/item-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("itemTypes.0.header.templates.0.title.0.property", title.id.to_string())
        .equals("itemTypes.0.header.templates.0.title.0.prefix", "");

    Ok(())
}

#[laravel::test]
async fn the_header_names_fitting_properties_of_its_type_only(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let mut books = books().await?;
    show(&mut books, &[(&["titre"], &[])]).await?;
    let dvds = create!(ItemType::factory() { slug: "dvds", position: 1 }).await?;
    create!(dvds.properties() {
        label: "Réalisateur",
        slug: "realisateur",
        kind: PropertyKind::Text,
        required: false,
        position: 0,
    })
    .await?;

    app.put(format!("/item-types/{}/header", books.id))
        .acting_as(&admin)
        .json(header(json!([
            { "title": zone(&["titre", "inconnu"]), "subtitle": zone(&["resume"]) },
            { "title": zone(&["lu"]), "subtitle": zone(&["realisateur"]) },
        ])))
        .await
        .assert_invalid_messages(&[
            ("header.templates.0.title.1.property", "errors.invalid"),
            ("header.templates.0.subtitle.0.property", "errors.invalid"),
            ("header.templates.1.title.0.property", "errors.invalid"),
            ("header.templates.1.subtitle.0.property", "errors.invalid"),
        ]);

    assert_eq!(
        reloaded(&books).await?.templates,
        templates(&books, &[(&["titre"], &[])]).await?
    );

    Ok(())
}

#[laravel::test]
async fn templates_without_any_property_are_left_out(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let books = books().await?;
    let empty = json!({ "title": [], "subtitle": [] });
    let save = |templates: Value| {
        app.put(format!("/item-types/{}/header", books.id))
            .acting_as(&admin)
            .json(header(templates))
    };

    save(json!([empty, { "title": zone(&["titre"]) }, empty]))
        .await
        .assert_redirect_to("/item-types");
    let kept = templates(&books, &[(&["titre"], &[])]).await?;
    assert_eq!(reloaded(&books).await?.templates, kept);

    // The errors count the others, as the page sends them.
    save(json!([empty, { "title": zone(&["titre"]) }, { "subtitle": zone(&["auteur"]) }]))
        .await
        .assert_invalid_messages(&[("header.templates.1.title", "errors.header_title_required")]);
    save(json!([empty]))
        .await
        .assert_invalid_messages(&[("header.templates", "errors.header_templates_required")]);
    assert_eq!(reloaded(&books).await?.templates, kept);

    Ok(())
}

#[laravel::test]
async fn a_property_appears_once_per_template(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let books = books().await?;
    let path = format!("/item-types/{}/header", books.id);

    app.put(&path)
        .acting_as(&admin)
        .json(header(json!([
            { "title": zone(&["titre", "auteur"]), "subtitle": zone(&["annee", "auteur"]) },
        ])))
        .await
        .assert_invalid_messages(&[("header.templates.0.subtitle.1.property", "errors.header_property_twice")]);

    app.put(&path)
        .acting_as(&admin)
        .json(header(json!([
            { "title": zone(&["titre"]), "subtitle": zone(&["auteur"]) },
            { "title": zone(&["titre"]), "subtitle": zone(&["auteur"]) },
        ])))
        .await
        .assert_redirect_to("/item-types");

    Ok(())
}

#[laravel::test]
async fn a_zone_holds_any_number_of_properties(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let notes = create!(ItemType::factory() { singular: "Note", plural: "Notes", slug: "notes" }).await?;
    let slugs: Vec<String> = (1..=25).map(|n| format!("champ-{n}")).collect();
    for (position, slug) in (0..).zip(&slugs) {
        create!(notes.properties() {
            label: slug.clone(),
            slug: slug.clone(),
            kind: PropertyKind::Text,
            required: false,
            position,
        })
        .await?;
    }
    let slugs: Vec<&str> = slugs.iter().map(String::as_str).collect();

    app.put(format!("/item-types/{}/header", notes.id))
        .acting_as(&admin)
        .json(header(
            json!([{ "title": zone(&slugs[..22]), "subtitle": zone(&slugs[22..]) }]),
        ))
        .await
        .assert_redirect_to("/item-types");

    let saved = reloaded(&notes).await?;
    assert_eq!(saved.templates[0].title.len(), 22);
    assert_eq!(saved.templates[0].subtitle.len(), 3);

    Ok(())
}

#[laravel::test]
async fn the_header_is_checked_field_by_field(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let books = books().await?;
    let path = format!("/item-types/{}/header", books.id);

    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "header": { "subtitle_position": "beside", "templates": [] } }))
        .await
        .assert_invalid_messages(&[("header.subtitle_position", "errors.invalid")]);

    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "header": { "templates": [{ "title": [{ "property": "" }] }] } }))
        .await
        .assert_invalid_messages(&[
            ("header.subtitle_position", "errors.invalid"),
            ("header.templates.0.title.0.property", "errors.invalid"),
        ]);

    app.put(&path)
        .acting_as(&admin)
        .json(header(json!([
            { "title": [], "subtitle": zone(&["auteur"]) },
            { "title": [{ "property": "titre", "prefix": "a".repeat(21), "suffix": " ".repeat(21) }] },
        ])))
        .await
        .assert_invalid_messages(&[
            ("header.templates.0.title", "errors.header_title_required"),
            ("header.templates.1.title.0.prefix", "errors.too_long"),
            ("header.templates.1.title.0.suffix", "errors.too_long"),
        ]);

    app.put(&path)
        .acting_as(&admin)
        .json(header(json!([])))
        .await
        .assert_invalid_messages(&[("header.templates", "errors.header_templates_required")]);

    let template = json!({ "title": zone(&["titre"]) });
    app.put(&path)
        .acting_as(&admin)
        .json(header(json!(vec![template; 101])))
        .await
        .assert_invalid_messages(&[("header.templates", "errors.invalid")]);

    app.put(&path)
        .acting_as(&admin)
        .json(header(
            json!([{ "title": [{ "property": "titre", "prefix": "é".repeat(20) }] }]),
        ))
        .await
        .assert_redirect_to("/item-types");

    assert_eq!(reloaded(&books).await?.templates[0].title[0].prefix, "é".repeat(20));

    Ok(())
}

#[laravel::test]
async fn a_type_without_property_fit_for_the_header_has_no_template(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/item-types")
        .acting_as(&admin)
        .json(json!({
            "singular": "Figurine",
            "plural": "Figurines",
            "gender": "feminine",
            "slug": "figurines",
            "properties": [
                { "label": "Description", "slug": "description", "kind": "long_text", "required": true },
                { "label": "Peinte", "slug": "peinte", "kind": "boolean", "required": false },
                { "label": "Site web", "slug": "site-web", "kind": "url", "required": false },
            ],
            "header": { "subtitle_position": "below", "templates": [] },
        }))
        .await
        .assert_redirect_to("/item-types");

    let figurines = ItemType::first_where(ItemType::slug.eq("figurines"))
        .await?
        .expect("the type");
    assert_eq!(figurines.header, Header::default());

    Ok(())
}

#[laravel::test]
async fn deleting_the_whole_title_of_a_template_is_refused(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let mut books = books().await?;
    show(&mut books, &[(&["titre", "auteur"], &[]), (&["titre"], &["auteur"])]).await?;
    let path = format!("/item-types/{}/properties", books.id);

    app.put(&path)
        .acting_as(&admin)
        .json(fields(&books, without("titre")).await?)
        .await
        .assert_invalid_messages(&[("properties", "errors.header_title_emptied")]);

    app.put(&path)
        .acting_as(&admin)
        .json(fields(&books, changing("titre", "kind", "boolean")).await?)
        .await
        .assert_invalid_messages(&[("properties", "errors.header_title_emptied")]);

    let title = books
        .properties()
        .filter(ItemTypeProperty::slug.eq("titre"))
        .first_or_fail()
        .await?;
    assert_eq!(title.kind, PropertyKind::Text);
    assert_eq!(books.properties().count().await?, 5);
    assert_eq!(
        reloaded(&books).await?.templates,
        templates(&books, &[(&["titre", "auteur"], &[]), (&["titre"], &["auteur"])]).await?
    );

    Ok(())
}

#[laravel::test]
async fn properties_leaving_the_header_merge_the_templates_they_told_apart(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let mut books = books().await?;
    show(
        &mut books,
        &[
            (&["titre"], &["auteur", "annee"]),
            (&["titre"], &["auteur"]),
            (&["titre", "annee"], &[]),
            (&["titre"], &[]),
        ],
    )
    .await?;
    let path = format!("/item-types/{}/properties", books.id);

    app.put(&path)
        .acting_as(&admin)
        .json(fields(&books, without("annee")).await?)
        .await
        .assert_redirect_to("/item-types");

    assert_eq!(
        reloaded(&books).await?.templates,
        templates(&books, &[(&["titre"], &["auteur"]), (&["titre"], &[])]).await?
    );

    app.put(&path)
        .acting_as(&admin)
        .json(fields(&books, changing("auteur", "kind", "long_text")).await?)
        .await
        .assert_redirect_to("/item-types");

    assert_eq!(
        reloaded(&books).await?.templates,
        templates(&books, &[(&["titre"], &[])]).await?
    );

    Ok(())
}

#[laravel::test]
async fn templates_with_different_displays_are_not_merged(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let mut books = books().await?;
    let mut shown = templates(&books, &[(&["titre"], &["auteur", "annee"]), (&["titre"], &["auteur"])]).await?;
    shown[1].subtitle[0].secondary = true;
    let header = Header {
        subtitle_position: SubtitlePosition::Below,
        templates: shown.clone(),
    };
    update!(books { header }).await?;

    app.put(format!("/item-types/{}/properties", books.id))
        .acting_as(&admin)
        .json(fields(&books, without("annee")).await?)
        .await
        .assert_redirect_to("/item-types");

    shown[0].subtitle.pop();
    assert_eq!(reloaded(&books).await?.templates, shown);

    Ok(())
}

#[laravel::test]
async fn renaming_a_property_leaves_the_header_as_is(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let mut books = books().await?;
    show(&mut books, &[(&["titre"], &["auteur"]), (&["titre"], &["auteur"])]).await?;
    let before = reloaded(&books).await?;

    app.put(format!("/item-types/{}/properties", books.id))
        .acting_as(&admin)
        .json(fields(&books, changing("auteur", "slug", "ecrivain")).await?)
        .await
        .assert_redirect_to("/item-types");

    assert_eq!(reloaded(&books).await?, before);

    Ok(())
}

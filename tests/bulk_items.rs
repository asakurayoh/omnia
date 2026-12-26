//! What changes several items at once: the selection that the page asks for, then the edit and the deletion, which reach
//! every item or none.

use std::collections::BTreeSet;

use app::models::{
    EntityType, Header, HeaderEntry, HeaderTemplate, Item, ItemType, ItemTypeProperty, PropertyKind, PropertyRules,
    PropertyValues, SharedProperty, TextFormat, User,
};
use app::testing::{activities, image_files};
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::storage;
use laravel::str::Ulid;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn item_type(plural: &str) -> laravel::Result<ItemType> {
    create!(ItemType::factory() {
        singular: plural.trim_end_matches('s'),
        plural,
        slug: plural.to_lowercase(),
    })
    .await
}

async fn property(
    item_type: &ItemType,
    label: &str,
    kind: PropertyKind,
    required: bool,
) -> laravel::Result<ItemTypeProperty> {
    create!(item_type.properties() {
        label,
        slug: label.to_lowercase(),
        kind,
        required,
        position: i32::try_from(item_type.properties().count().await?)?,
    })
    .await
}

/// A Year that every one of `types` uses, required by the last one, with the property of each.
async fn shared_year(types: &[&ItemType]) -> laravel::Result<(SharedProperty, Vec<ItemTypeProperty>)> {
    let shared = create!(SharedProperty {
        label: "Year",
        slug: "year",
        kind: PropertyKind::Number,
    })
    .await?;
    let mut properties = Vec::new();
    for (position, item_type) in types.iter().enumerate() {
        let mut year = property(item_type, "Year", PropertyKind::Number, position + 1 == types.len()).await?;
        update!(year {
            shared_property_id: Some(shared.id),
        })
        .await?;
        properties.push(year);
    }

    Ok((shared, properties))
}

/// Authors with a name, who are also their title.
async fn authors() -> laravel::Result<(EntityType, Ulid)> {
    let authors = create!(EntityType::factory() { slug: "authors" }).await?;
    let name = create!(authors.properties() {
        label: "Name",
        slug: "name",
        kind: PropertyKind::Text,
        required: true,
        position: 0,
    })
    .await?;

    Ok((authors, name.id))
}

async fn author(authors: &(EntityType, Ulid), name: &str) -> laravel::Result<Ulid> {
    let author = create!(authors.0.entities() {
        title: Some(name.to_string()),
        values: PropertyValues::from([(authors.1, json!(name))]),
    })
    .await?;

    Ok(author.id)
}

async fn item(user: &User, item_type: &ItemType, values: Vec<(Ulid, Value)>) -> laravel::Result<Item> {
    create!(Item::factory() {
        user_id: user.id,
        item_type_id: item_type.id,
        values: PropertyValues::from_iter(values),
    })
    .await
}

async fn value_of(item: &Item, property: Ulid) -> laravel::Result<Option<Value>> {
    Ok(Item::find_or_fail(item.id).await?.values.get(&property).cloned())
}

fn ids(items: &[&Item]) -> Vec<Ulid> {
    items.iter().map(|item| item.id).collect()
}

#[laravel::test]
async fn an_edit_sets_one_property_of_each_item_and_logs_each(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut books = item_type("Books").await?;
    let title = property(&books, "Title", PropertyKind::Text, true).await?;
    let year = property(&books, "Year", PropertyKind::Number, false).await?;
    let entry = HeaderEntry {
        property: year.id,
        prefix: String::new(),
        suffix: String::new(),
        secondary: false,
        fields: Vec::new(),
    };
    update!(books {
        header: Header {
            templates: vec![HeaderTemplate {
                title: vec![entry],
                subtitle: Vec::new(),
            }],
            ..Header::default()
        },
    })
    .await?;
    // Its title is missing, which this edit isn't about.
    let untitled = item(&user, &books, vec![]).await?;
    let dune = item(&user, &books, vec![(title.id, json!("Dune")), (year.id, json!(1965))]).await?;
    let already = item(&user, &books, vec![(year.id, json!(1990))]).await?;
    let left = item(&user, &books, vec![(year.id, json!(2001))]).await?;
    let before = activities().await?.len();

    app.put("/items/bulk")
        .acting_as(&user)
        .json(json!({
            "ids": ids(&[&untitled, &dune, &already, &dune]),
            "property_id": year.id,
            "action": "replace",
            "value": 1990,
        }))
        .await
        .assert_valid(&[])
        .assert_redirect_to("/");

    for item in [&untitled, &dune, &already] {
        assert_eq!(value_of(item, year.id).await?, Some(json!(1990)));
    }
    assert_eq!(value_of(&dune, title.id).await?, Some(json!("Dune")));
    assert_eq!(Item::find_or_fail(dune.id).await?.title.as_deref(), Some("1990"));
    assert_eq!(value_of(&left, year.id).await?, Some(json!(2001)));
    // The one that had the value already has no entry.
    let entries = activities().await?;
    let logged: BTreeSet<_> = entries[before..]
        .iter()
        .map(|entry| {
            (
                entry.event.as_deref(),
                entry.subject_id.as_ref().map(ToString::to_string),
            )
        })
        .collect();
    let expected = BTreeSet::from([&untitled, &dune].map(|item| (Some("updated"), Some(item.id.to_string()))));
    assert_eq!(logged, expected);
    assert_eq!(entries.len(), before + 2);

    app.put("/items/bulk")
        .acting_as(&user)
        .json(json!({ "ids": ids(&[&untitled, &dune]), "property_id": year.id, "action": "empty" }))
        .await
        .assert_valid(&[]);
    assert_eq!(value_of(&dune, year.id).await?, None);
    assert_eq!(value_of(&already, year.id).await?, Some(json!(1990)));

    Ok(())
}

#[laravel::test]
async fn a_property_with_several_entities_can_be_added_to(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let books = item_type("Books").await?;
    let authors = authors().await?;
    let (gaiman, pratchett) = (author(&authors, "Gaiman").await?, author(&authors, "Pratchett").await?);
    let mut written_by = property(&books, "Author", PropertyKind::Entity, false).await?;
    update!(written_by {
        entity_type_id: Some(authors.0.id),
        multiple: true,
    })
    .await?;
    let year = property(&books, "Year", PropertyKind::Number, false).await?;
    let none = item(&user, &books, vec![]).await?;
    let other = item(&user, &books, vec![(written_by.id, json!([pratchett]))]).await?;
    let both = item(&user, &books, vec![(written_by.id, json!([gaiman, pratchett]))]).await?;
    let send = |action: &'static str, property: Ulid, value: Value| {
        app.put("/items/bulk").acting_as(&user).json(
            json!({ "ids": ids(&[&none, &other, &both]), "property_id": property, "action": action, "value": value }),
        )
    };

    send("add", written_by.id, json!([gaiman])).await.assert_valid(&[]);
    assert_eq!(value_of(&none, written_by.id).await?, Some(json!([gaiman])));
    assert_eq!(value_of(&other, written_by.id).await?, Some(json!([pratchett, gaiman])));
    assert_eq!(value_of(&both, written_by.id).await?, Some(json!([gaiman, pratchett])));

    send("replace", written_by.id, json!([pratchett]))
        .await
        .assert_valid(&[]);
    for item in [&none, &other, &both] {
        assert_eq!(value_of(item, written_by.id).await?, Some(json!([pratchett])));
    }

    send("add", year.id, json!(1990))
        .await
        .assert_invalid_messages(&[("action", "errors.invalid")]);
    send("add", written_by.id, json!([]))
        .await
        .assert_invalid_messages(&[(format!("values.{}", written_by.id).as_str(), "errors.required")]);

    Ok(())
}

#[laravel::test]
async fn items_of_several_types_only_take_a_property_they_all_share(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (books, films, games) = (
        item_type("Books").await?,
        item_type("Films").await?,
        item_type("Games").await?,
    );
    let (shared, years) = shared_year(&[&books, &films]).await?;
    let book = item(&user, &books, vec![(years[0].id, json!(1965))]).await?;
    let film = item(&user, &films, vec![(years[1].id, json!(1984))]).await?;
    let game = item(&user, &games, vec![]).await?;
    let send = |items: Vec<Ulid>, action: &'static str| {
        app.put("/items/bulk")
            .acting_as(&user)
            .json(json!({ "ids": items, "property_id": shared.id, "action": action, "value": 2021 }))
    };

    // Films require it.
    send(ids(&[&book, &film]), "empty")
        .await
        .assert_invalid_messages(&[(format!("values.{}", shared.id).as_str(), "errors.required")]);
    assert_eq!(value_of(&book, years[0].id).await?, Some(json!(1965)));
    send(ids(&[&book, &film, &game]), "replace")
        .await
        .assert_invalid_messages(&[("property_id", "errors.property_not_common")]);
    assert_eq!(value_of(&book, years[0].id).await?, Some(json!(1965)));

    send(ids(&[&book, &film]), "replace").await.assert_valid(&[]);
    assert_eq!(value_of(&book, years[0].id).await?, Some(json!(2021)));
    assert_eq!(value_of(&film, years[1].id).await?, Some(json!(2021)));

    send(ids(&[&book]), "empty").await.assert_valid(&[]);
    assert_eq!(value_of(&book, years[0].id).await?, None);

    Ok(())
}

#[laravel::test]
async fn a_shared_property_takes_a_value_whose_format_is_accepted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (books, films) = (item_type("Books").await?, item_type("Films").await?);
    let shared = create!(SharedProperty {
        label: "Code",
        slug: "code",
        kind: PropertyKind::Text,
    })
    .await?;
    let mut items = Vec::new();
    for item_type in [&books, &films] {
        let mut code = property(item_type, "Code", PropertyKind::Text, false).await?;
        update!(code {
            shared_property_id: Some(shared.id),
            rules: Some(PropertyRules {
                format: Some(TextFormat::Isbn),
                ..PropertyRules::default()
            }),
        })
        .await?;
        items.push((item(&user, item_type, vec![]).await?, code.id));
    }
    let field = format!("values.{}", shared.id);
    let send = |accepted: Vec<Ulid>| {
        app.put("/items/bulk").acting_as(&user).json(json!({
            "ids": [items[0].0.id, items[1].0.id],
            "property_id": shared.id,
            "action": "replace",
            "value": "123",
            "accept_format": accepted,
        }))
    };

    send(vec![]).await.assert_invalid(&[&field]);
    for (item, code) in &items {
        assert_eq!(value_of(item, *code).await?, None);
    }

    send(vec![shared.id]).await.assert_valid(&[]);
    for (item, code) in &items {
        assert_eq!(value_of(item, *code).await?, Some(json!("123")));
    }

    Ok(())
}

#[laravel::test]
async fn an_edit_or_a_deletion_refused_for_one_item_changes_none(app: Application) -> laravel::Result<()> {
    let (user, other) = (User::factory().create().await?, User::factory().create().await?);
    let books = item_type("Books").await?;
    let mut year = property(&books, "Year", PropertyKind::Number, true).await?;
    update!(year {
        rules: Some(PropertyRules {
            max: Some(2100),
            ..PropertyRules::default()
        }),
    })
    .await?;
    let mine = item(&user, &books, vec![(year.id, json!(1965))]).await?;
    let theirs = item(&other, &books, vec![(year.id, json!(1965))]).await?;
    let gone = item(&user, &books, vec![]).await?;
    gone.clone().delete().await?;
    let before = activities().await?.len();
    let edit = |ids: Vec<Ulid>, action: &'static str, value: Value| {
        app.put("/items/bulk")
            .acting_as(&user)
            .json(json!({ "ids": ids, "property_id": year.id, "action": action, "value": value }))
    };
    let field = format!("values.{}", year.id);

    edit(ids(&[&mine]), "replace", json!(2101))
        .await
        .assert_invalid_messages(&[(field.as_str(), "errors.at_most?max=2100")]);
    edit(ids(&[&mine]), "replace", json!(null))
        .await
        .assert_invalid_messages(&[(field.as_str(), "errors.required")]);
    edit(ids(&[&mine]), "empty", json!(null))
        .await
        .assert_invalid_messages(&[(field.as_str(), "errors.required")]);
    for refused in [&theirs, &gone] {
        edit(ids(&[&mine, refused]), "replace", json!(2000))
            .await
            .assert_invalid_messages(&[("ids", "errors.items_gone")]);
        app.delete("/items/bulk")
            .acting_as(&user)
            .json(json!({ "ids": ids(&[&mine, refused]) }))
            .await
            .assert_invalid_messages(&[("ids", "errors.items_gone")]);
    }

    for item in [&mine, &theirs] {
        assert_eq!(value_of(item, year.id).await?, Some(json!(1965)));
    }
    assert_eq!(activities().await?.len(), before);

    Ok(())
}

#[laravel::test]
async fn an_action_takes_at_most_500_items(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let books = item_type("Books").await?;
    let year = property(&books, "Year", PropertyKind::Number, false).await?;
    let mut all = Vec::new();
    for _ in 0..501 {
        all.push(item(&user, &books, vec![]).await?.id);
    }
    let most = &all[..500];
    let edit = |ids: &[Ulid]| {
        app.put("/items/bulk")
            .acting_as(&user)
            .json(json!({ "ids": ids, "property_id": year.id, "action": "replace", "value": 1990 }))
    };
    let edited = async || {
        Item::query()
            .get()
            .await
            .map(|items| items.iter().filter(|item| !item.values.is_empty()).count())
    };

    edit(&all)
        .await
        .assert_invalid_messages(&[("ids", "errors.too_many_items?max=500")]);
    assert_eq!(edited().await?, 0);
    app.delete("/items/bulk")
        .acting_as(&user)
        .json(json!({ "ids": all }))
        .await
        .assert_invalid_messages(&[("ids", "errors.too_many_items?max=500")]);
    assert_eq!(Item::query().count().await?, 501);
    app.get("/items/selection?list=all")
        .acting_as(&user)
        .header("Accept", "application/json")
        .await
        .assert_unprocessable()
        .assert_json_path("errors.ids.0", "errors.too_many_items?max=500");

    edit(most).await.assert_valid(&[]);
    assert_eq!(edited().await?, 500);
    app.delete("/items/bulk")
        .acting_as(&user)
        .json(json!({ "ids": most }))
        .await
        .assert_valid(&[]);
    assert_eq!(Item::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_deletion_removes_the_items_with_their_images_and_logs_each(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let books = item_type("Books").await?;
    for _ in 0..3 {
        app.post("/items")
            .acting_as(&user)
            .form([("item_type_id", books.id.to_string()), ("values", "{}".into())])
            .attach("image", Attachment::fake_image("cover.png", 40, 40))
            .await
            .assert_valid(&[]);
    }
    let items = Item::query().order_by(Item::id).get().await?;
    let before = activities().await?.len();

    app.delete("/items/bulk")
        .acting_as(&user)
        .json(json!({ "ids": ids(&[&items[0], &items[1]]) }))
        .await
        .assert_valid(&[])
        .assert_redirect_to("/");

    assert_eq!(Item::query().pluck(Item::id).await?, [items[2].id]);
    let kept = format!("images/{}/", items[2].image.as_ref().expect("an image").id);
    let files = image_files().await?;
    assert!(!files.is_empty() && files.iter().all(|file| file.starts_with(&kept)));
    let entries = activities().await?;
    assert_eq!(entries.len(), before + 2);
    assert!(
        entries[before..]
            .iter()
            .all(|entry| entry.event.as_deref() == Some("deleted"))
    );

    Ok(())
}

#[laravel::test]
async fn every_match_of_a_list_can_be_selected(app: Application) -> laravel::Result<()> {
    let (user, other) = (User::factory().create().await?, User::factory().create().await?);
    let (books, films) = (item_type("Books").await?, item_type("Films").await?);
    let year = property(&books, "Year", PropertyKind::Number, false).await?;
    let authors = authors().await?;
    let gaiman = author(&authors, "Gaiman").await?;
    let mut written_by = property(&books, "Author", PropertyKind::Entity, false).await?;
    update!(written_by {
        entity_type_id: Some(authors.0.id)
    })
    .await?;
    // More than a page.
    let mut recent = Vec::new();
    for _ in 0..30 {
        recent.push(item(&user, &books, vec![(year.id, json!(2020))]).await?.id);
    }
    let old = item(
        &user,
        &books,
        vec![(year.id, json!(1990)), (written_by.id, json!([gaiman]))],
    )
    .await?;
    let film = item(&user, &films, vec![]).await?;
    item(&other, &books, vec![(year.id, json!(2020))]).await?;
    recent.sort();
    let selected = async |query: String| {
        let ids = app
            .get(format!("/items/selection{query}"))
            .acting_as(&user)
            .await
            .assert_ok()
            .json();
        let mut ids: Vec<Ulid> = serde_json::from_value(ids).expect("a list of ids");
        ids.sort();
        ids
    };

    let of_books = format!("?list={}", books.id);
    assert_eq!(selected(format!("{of_books}&filters[year]=2020")).await, recent);
    assert_eq!(selected(of_books).await.len(), 31);
    assert_eq!(selected(format!("?list=all&entity={gaiman}")).await, [old.id]);
    assert!(selected("?list=all".into()).await.contains(&film.id));

    Ok(())
}

#[laravel::test]
async fn a_list_that_isnt_one_never_selects_the_whole_collection(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let books = item_type("Books").await?;
    let book = item(&user, &books, vec![]).await?;
    let select = |query: &str| {
        app.get(format!("/items/selection{query}"))
            .acting_as(&user)
            .header("Accept", "application/json")
    };

    for query in ["", "?list=", "?list[]=all"] {
        select(query).await.assert_bad_request();
    }
    for (query, field) in [("?list=books", "list"), ("?list=all&entity=gaiman", "entity")] {
        select(query)
            .await
            .assert_unprocessable()
            .assert_json_path(&format!("errors.{field}.0"), "errors.invalid");
    }
    // Ids that are no longer those of a type or of an entity.
    select(&format!("?list={}", book.id)).await.assert_not_found();
    select(&format!("?list=all&entity={}", book.id))
        .await
        .assert_ok()
        .assert_json_count(0);

    Ok(())
}

#[laravel::test]
async fn the_page_only_knows_the_selected_items_of_the_user(app: Application) -> laravel::Result<()> {
    let (user, other) = (User::factory().create().await?, User::factory().create().await?);
    let books = item_type("Books").await?;
    let mut mine = item(&user, &books, vec![]).await?;
    update!(mine {
        title: Some("Dune".to_string())
    })
    .await?;
    let theirs = item(&other, &books, vec![]).await?;
    let gone = item(&user, &books, vec![]).await?;
    gone.clone().delete().await?;

    app.post("/items/selection")
        .acting_as(&user)
        .json(json!({ "ids": [mine.id, theirs.id, gone.id] }))
        .await
        .assert_ok()
        .assert_exact_json(json!([
            { "id": mine.id, "item_type_id": books.id, "title": "Dune", "links": {}, "linked_by": [] }
        ]));

    Ok(())
}

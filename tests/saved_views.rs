//! The views of the lists of items and entities: the filters that a user named, and the one that the address says is
//! chosen. Two saved at the same time are in `concurrent_saves.rs`.

use app::models::{
    Entity, EntityType, EntityTypeProperty, Item, ItemType, ItemTypeProperty, PropertyKind, SavedView, User,
};
use app::testing::activities;
use laravel::Application;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

struct Books {
    item_type: ItemType,
    title: ItemTypeProperty,
    year: ItemTypeProperty,
    read: ItemTypeProperty,
    author: ItemTypeProperty,
}

async fn authors() -> laravel::Result<(EntityType, EntityTypeProperty)> {
    let authors = create!(EntityType::factory() { slug: "authors" }).await?;
    let name = create!(authors.properties() {
        label: "Name",
        slug: "name",
        kind: PropertyKind::Text,
        required: false,
        position: 0,
    })
    .await?;

    Ok((authors, name))
}

async fn books(authors: &EntityType) -> laravel::Result<Books> {
    let books = create!(ItemType::factory() { slug: "books" }).await?;
    let property = async |slug: &str, kind, position| {
        create!(books.properties() {
            label: slug,
            slug,
            kind,
            required: false,
            entity_type_id: (kind == PropertyKind::Entity).then_some(authors.id),
            position,
        })
        .await
    };

    Ok(Books {
        title: property("title", PropertyKind::Text, 0).await?,
        year: property("year", PropertyKind::Number, 1).await?,
        read: property("read", PropertyKind::Boolean, 2).await?,
        author: property("author", PropertyKind::Entity, 3).await?,
        item_type: books,
    })
}

async fn save(app: &Application, user: &User, form: Value) -> TestResponse {
    app.post("/saved-views").acting_as(user).json(form).await
}

/// The user's only view with this name.
async fn view(user: &User, name: &str) -> laravel::Result<SavedView> {
    SavedView::owned_by(user).filter(SavedView::name.eq(name)).sole().await
}

/// A view of the books, saved from the page.
async fn book_view(
    app: &Application,
    user: &User,
    books: &Books,
    name: &str,
    filters: Value,
) -> laravel::Result<SavedView> {
    let form = json!({ "item_type_id": books.item_type.id, "name": name, "filters": filters });
    save(app, user, form).await.assert_redirect();

    view(user, name).await
}

/// What the page at `path` gives as `prop`.
async fn prop(app: &Application, user: &User, path: &str, prop: &str) -> Value {
    let response = app.get(path).acting_as(user).await;

    response
        .assert_ok()
        .assert_inertia()
        .prop(prop)
        .expect("the page has it")
        .clone()
}

fn choice(view: &SavedView, filters: Value) -> Value {
    json!({ "id": view.id, "name": view.name, "filters": filters })
}

#[laravel::test]
async fn filters_are_saved_under_a_name_by_the_ids_of_their_properties(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (authors, name) = authors().await?;
    let books = books(&authors).await?;
    let herbert = create!(Entity::factory() { entity_type_id: authors.id }).await?;
    let recorded = activities().await?.len();

    let filters = json!({
        "title": { "is": "empty" },
        "year": { "from": "1960", "to": "1969" },
        "read": "no",
        "author": herbert.id,
    });
    let form = json!({ "item_type_id": books.item_type.id, "name": " Sixties ", "filters": filters });
    app.post("/saved-views")
        .acting_as(&user)
        .json(form)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast.message", "views.saved")
        .flash("toast.params.name", "Sixties");
    let sixties = view(&user, "Sixties").await?;
    assert_eq!(
        serde_json::to_value(&sixties.filters)?,
        json!({
            books.title.id.to_string(): { "is": "empty" },
            books.year.id.to_string(): { "from": "1960", "to": "1969" },
            books.read.id.to_string(): "no",
            books.author.id.to_string(): herbert.id,
        })
    );

    // The page gives them back as the address has them, and saving doesn't choose the view.
    assert_eq!(
        prop(&app, &user, "/collection/books", "views").await,
        json!({ "chosen": null, "choices": [choice(&sixties, filters)] })
    );

    // An entity type has its own, even under the same name.
    let form = json!({ "entity_type_id": authors.id, "name": "Sixties", "filters": { "name": "her" } });
    save(&app, &user, form).await.assert_redirect();
    let of_authors = SavedView::owned_by(&user)
        .filter(SavedView::entity_type_id.eq(Some(authors.id)))
        .sole()
        .await?;
    assert_eq!(
        serde_json::to_value(&of_authors.filters)?,
        json!({ name.id.to_string(): "her" })
    );
    let path = format!("/entities/authors?filters[name]=her&view={}", of_authors.id);
    assert_eq!(
        prop(&app, &user, &path, "views").await,
        json!({ "chosen": of_authors.id, "choices": [choice(&of_authors, json!({ "name": "her" }))] })
    );

    // Every item has no filters, so no views.
    let path = format!("/?view={}", sixties.id);
    assert_eq!(
        prop(&app, &user, &path, "views").await,
        json!({ "chosen": null, "choices": [] })
    );
    assert_eq!(activities().await?.len(), recorded);

    Ok(())
}

#[laravel::test]
async fn a_view_needs_a_name_a_filter_and_one_list(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (authors, _) = authors().await?;
    let books = books(&authors).await?;
    let id = books.item_type.id;
    let read = json!({ "read": "no" });

    for (form, field, message) in [
        (
            json!({ "item_type_id": id, "name": " ", "filters": read }),
            "name",
            "errors.required",
        ),
        (
            json!({ "item_type_id": id, "name": "a".repeat(256), "filters": read }),
            "name",
            "errors.too_long",
        ),
        (
            json!({ "item_type_id": id, "name": "Unread" }),
            "filters",
            "errors.view_without_filter",
        ),
        // None that the list has.
        (
            json!({ "item_type_id": id, "name": "Unread", "filters": { "read": "maybe", "gone": "x" } }),
            "filters",
            "errors.view_without_filter",
        ),
        (
            json!({ "name": "Unread", "filters": read }),
            "item_type_id",
            "errors.invalid",
        ),
        (
            json!({ "item_type_id": id, "entity_type_id": authors.id, "name": "Unread", "filters": read }),
            "entity_type_id",
            "errors.invalid",
        ),
    ] {
        save(&app, &user, form)
            .await
            .assert_invalid_messages(&[(field, message)]);
    }
    let form = json!({ "item_type_id": laravel::str::ulid(), "name": "Unread", "filters": read });
    save(&app, &user, form).await.assert_not_found();
    assert_eq!(SavedView::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_name_is_taken_in_the_same_list_whatever_its_case(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let (authors, _) = authors().await?;
    let books = books(&authors).await?;
    let unread = json!({ "read": "no" });

    book_view(&app, &user, &books, "Été", unread.clone()).await?;
    let mut classics = book_view(&app, &user, &books, "Classics", json!({ "year": { "to": "1970" } })).await?;
    // An accent makes another name, and so does another user.
    book_view(&app, &user, &books, "Ete", unread.clone()).await?;
    book_view(&app, &other, &books, "Été", unread.clone()).await?;

    let form = json!({ "item_type_id": books.item_type.id, "name": "éTÉ", "filters": unread });
    let taken = [("name", "errors.view_name_taken")];
    save(&app, &user, form).await.assert_invalid_messages(&taken);
    let path = format!("/saved-views/{}", classics.id);
    app.put(&path)
        .acting_as(&user)
        .json(json!({ "name": "ÉTÉ" }))
        .await
        .assert_invalid_messages(&taken);

    // Its own name isn't taken.
    app.put(&path)
        .acting_as(&user)
        .json(json!({ "name": "CLASSICS" }))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast.message", "views.renamed");
    let filters = classics.filters.clone();
    classics.refresh().await?;
    assert_eq!(classics.name, "CLASSICS");
    assert_eq!(classics.filters, filters);

    // In alphabetical order, whatever the case and the accents.
    book_view(&app, &user, &books, "dune", unread).await?;
    let views = prop(&app, &user, "/collection/books", "views").await;
    let names: Vec<&str> = views["choices"]
        .as_array()
        .expect("the views")
        .iter()
        .filter_map(|view| view["name"].as_str())
        .collect();
    assert_eq!(names, ["CLASSICS", "dune", "Été", "Ete"]);

    Ok(())
}

#[laravel::test]
async fn the_address_says_which_view_is_chosen(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (authors, _) = authors().await?;
    let books = books(&authors).await?;
    for _ in 0..31 {
        create!(Item::factory() { user_id: user.id, item_type_id: books.item_type.id }).await?;
    }
    let untitled = book_view(&app, &user, &books, "Untitled", json!({ "title": { "is": "empty" } })).await?;
    let chosen =
        async |query: &str| prop(&app, &user, &format!("/collection/books?{query}"), "views").await["chosen"].clone();
    let filter = "filters[title][is]=empty";
    let id = untitled.id;

    // Whatever the page and the order.
    assert_eq!(chosen(&format!("{filter}&view={id}")).await, json!(id));
    assert_eq!(
        chosen(&format!("{filter}&view={id}&sort=title&page=2")).await,
        json!(id)
    );
    // Never because its filters are the same, nor with other filters.
    assert_eq!(chosen(filter).await, Value::Null);
    assert_eq!(
        chosen(&format!("{filter}&filters[year]=1965&view={id}")).await,
        Value::Null
    );
    assert_eq!(chosen(&format!("view={id}")).await, Value::Null);

    // The links to the other pages keep it, but not one that isn't chosen.
    let next = async |view: &str| {
        let path = format!("/collection/books?{filter}&view={view}");
        let items = prop(&app, &user, &path, "items").await;
        assert_eq!(items["total"], 31, "the filters apply with {view}");

        items["next_page_url"].as_str().expect("another page").to_owned()
    };
    assert!(next(&id.to_string()).await.contains(&format!("view={id}")));
    for ignored in ["nonsense", &laravel::str::ulid().to_string()] {
        assert!(!next(ignored).await.contains("view="));
    }

    Ok(())
}

#[laravel::test]
async fn a_view_belongs_to_one_user_and_one_list(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().admin().create().await?;
    let (authors, _) = authors().await?;
    let books = books(&authors).await?;
    let films = create!(ItemType::factory() { slug: "films" }).await?;
    create!(films.properties() {
        label: "Read",
        slug: "read",
        kind: PropertyKind::Boolean,
        required: false,
        position: 0,
    })
    .await?;
    let unread = book_view(&app, &user, &books, "Unread", json!({ "read": "no" })).await?;
    let query = format!("filters[read]=no&view={}", unread.id);

    // Someone else, or another list with the same filter: the filters still apply.
    for (reader, slug) in [(&other, "books"), (&user, "films")] {
        let path = format!("/collection/{slug}?{query}");
        assert_eq!(
            prop(&app, reader, &path, "views").await,
            json!({ "chosen": null, "choices": [] }),
            "{slug}"
        );
        assert_eq!(prop(&app, reader, &path, "filters").await, json!({ "read": "no" }));
    }

    let path = format!("/saved-views/{}", unread.id);
    app.put(&path)
        .acting_as(&other)
        .json(json!({ "name": "Mine" }))
        .await
        .assert_not_found();
    app.delete(&path).acting_as(&other).await.assert_not_found();
    assert_eq!(view(&user, "Unread").await?.id, unread.id);

    app.delete(&path)
        .acting_as(&user)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast.message", "views.deleted")
        .flash("toast.params.name", "Unread");
    assert_eq!(SavedView::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_view_outlives_the_changes_of_its_type(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (authors, _) = authors().await?;
    let mut books = books(&authors).await?;
    let herbert = create!(Entity::factory() { entity_type_id: authors.id }).await?;
    let sent = json!({ "title": "dune", "year": "1965", "read": "no", "author": herbert.id });
    let dune = book_view(&app, &user, &books, "Dune", sent).await?;
    let id = dune.id;
    // What choosing it gives, then whether the page it leads to says that it's chosen.
    let filters = async || {
        let views = prop(&app, &user, "/collection/books", "views").await;

        views["choices"][0]["filters"].clone()
    };
    let is_chosen = async |query: &str| {
        let path = format!("/collection/books?{query}&view={id}");

        prop(&app, &user, &path, "views").await["chosen"] == json!(id)
    };

    let title = &mut books.title;
    update!(title {
        slug: "name",
        label: "Name"
    })
    .await?;
    let renamed = json!({ "name": "dune", "year": "1965", "read": "no", "author": herbert.id });
    assert_eq!(filters().await, renamed);
    let author = format!("filters[author]={}", herbert.id);
    let rest = format!("filters[year]=1965&filters[read]=no&{author}");
    assert!(is_chosen(&format!("filters[name]=dune&{rest}")).await);
    // An old address no longer has all of the filters.
    assert!(!is_chosen(&format!("filters[title]=dune&{rest}")).await);

    let year = &mut books.year;
    update!(year { filterable: false }).await?;
    assert_eq!(
        filters().await,
        json!({ "name": "dune", "read": "no", "author": herbert.id })
    );
    books.title.delete().await?;
    assert_eq!(filters().await, json!({ "read": "no", "author": herbert.id }));
    herbert.delete().await?;
    assert_eq!(filters().await, json!({ "read": "no" }));
    // The address of a page opened before does too: both lost the same filters.
    assert!(is_chosen(&format!("filters[name]=dune&{rest}")).await);

    // Nothing was lost: a property filterable again is back in the view.
    update!(year { filterable: true }).await?;
    assert_eq!(filters().await, json!({ "year": "1965", "read": "no" }));

    // Without any filter left, it can still be chosen, then deleted.
    books.year.delete().await?;
    books.read.delete().await?;
    assert_eq!(filters().await, json!({}));
    assert!(is_chosen("").await);

    Ok(())
}

#[laravel::test]
async fn a_view_of_an_entity_merged_shows_the_one_kept(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;
    let (authors, _) = authors().await?;
    let books = books(&authors).await?;
    let author = async || create!(Entity::factory() { entity_type_id: authors.id }).await;
    let (kept, deleted, other) = (author().await?, author().await?, author().await?);
    let merged = json!({ "author": deleted.id, "year": { "from": "1960" } });
    let merged = book_view(&app, &user, &books, "Merged", merged).await?;
    let another = book_view(&app, &user, &books, "Other", json!({ "author": other.id })).await?;

    app.post(format!("/entities/{}/merge", kept.id))
        .acting_as(&admin)
        .json(json!({ "with": deleted.id }))
        .await
        .assert_redirect();

    let filters = async |view: &SavedView| -> laravel::Result<Value> {
        let view = SavedView::find_or_fail(view.id).await?;

        Ok(serde_json::to_value(&*view.filters)?)
    };
    let (author, year) = (books.author.id.to_string(), books.year.id.to_string());
    assert_eq!(
        filters(&merged).await?,
        json!({ &author: kept.id, year: { "from": "1960" } })
    );
    assert_eq!(filters(&another).await?, json!({ author: other.id }));

    Ok(())
}

#[laravel::test]
async fn views_go_with_their_user_or_their_type(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let (authors, _) = authors().await?;
    let books = books(&authors).await?;
    let unread = json!({ "read": "no" });
    book_view(&app, &user, &books, "Unread", unread.clone()).await?;
    book_view(&app, &other, &books, "Unread", unread).await?;
    let form = json!({ "entity_type_id": authors.id, "name": "H", "filters": { "name": "h" } });
    save(&app, &other, form).await.assert_redirect();

    user.delete().await?;
    assert_eq!(SavedView::query().count().await?, 2);
    books.item_type.delete().await?;
    assert_eq!(view(&other, "H").await?.entity_type_id, Some(authors.id));
    assert_eq!(SavedView::query().count().await?, 1);
    authors.delete().await?;
    assert_eq!(SavedView::query().count().await?, 0);

    Ok(())
}

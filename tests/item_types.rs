use app::actions::item_types::{self, Choices, Refused};
use app::actions::memberships;
use app::models::{Field, FieldKind, FieldPlace, Gender, ItemType, Role, Space, User};
use app::support::icons;
use app::support::locale::Locale;
use app::testing::{create_committing, install, journal, rebuild_database, routes, sources};
use laravel::http::Method;
use laravel::model::create;
use laravel::str;
use laravel::task;
use serde_json::Value;
use tenancy::testing::prelude::*;

fn choices(plural_name: &str, address: &str) -> Choices {
    Choices {
        plural_name: plural_name.to_owned(),
        singular_name: "Thing".to_owned(),
        address: address.to_owned(),
        gender: None,
        icon: "book".to_owned(),
    }
}

fn form<'a>(plural_name: &'a str, address: &'a str) -> Vec<(&'a str, &'a str)> {
    vec![
        ("plural_name", plural_name),
        ("singular_name", "Thing"),
        ("address", address),
        ("icon", "book"),
    ]
}

/// A space with this language, and its manager.
async fn space_with_manager(address: &str, language: Locale) -> laravel::Result<(Space, User)> {
    let space = create!(Space::factory() { address: address, language: language }).await?;
    let sam = create!(User::factory() { name: "Sam" }).await?;
    memberships::add(&sam, &space, Role::Manager).await?;

    Ok((space, sam))
}

async fn create(by: &User, space: &Space, name: &str) -> laravel::Result<ItemType> {
    Ok(item_types::create(by, space, choices(name, &name.to_lowercase()))
        .await?
        .unwrap())
}

async fn names(space: &Space) -> laravel::Result<Vec<String>> {
    let types = item_types::all(space).await?;

    Ok(types.into_iter().map(|item_type| item_type.plural_name).collect())
}

#[laravel::test]
async fn only_managers_and_visitors_open_the_pages(app: Application) -> laravel::Result<()> {
    let superadmin = install(Locale::En).await?;
    let (family, sam) = space_with_manager("family", Locale::En).await?;
    let books = create(&sam, &family, "Books").await?;
    let pages: Vec<_> = routes(&app)
        .await?
        .into_iter()
        .filter(|(_, uri)| uri.starts_with("/{tenant}/item-types") || uri.starts_with("/{tenant}/types-d-items"))
        // Those of the fields are in `tests/fields.rs`...
        .filter(|(_, uri)| !uri.contains("{type}/"))
        .map(|(method, uri)| {
            let path = uri
                .replace("{tenant}", "family")
                .replace("{type}", &books.id.to_string());
            (method, path)
        })
        .collect();
    assert_eq!(pages.len(), 14, "{pages:?}");

    for role in [Role::Member, Role::Reader] {
        let user = User::factory().create().await?;
        memberships::add(&user, &family, role).await?;
        for (method, path) in &pages {
            let response = app.request(method.clone(), path).acting_as(&user).await;
            if *method == Method::GET && path.contains("types-d-items") {
                response.assert_redirect();
            } else {
                response.assert_forbidden();
            }
        }
        app.get("/family")
            .acting_as(&user)
            .await
            .assert_inertia()
            .equals("currentSpace.links.itemTypes", Value::Null);
    }
    app.get("/family/item-types")
        .acting_as(&superadmin)
        .await
        .assert_not_found();
    assert_eq!(names(&family).await?, ["Books"]);

    app.post(format!("/admin/spaces/{}/visit", family.id))
        .acting_as(&superadmin)
        .await
        .assert_redirect_to("/family");
    app.get("/family/item-types")
        .acting_as(&superadmin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("currentSpace.links.itemTypes", "/family/item-types");
    app.post("/family/item-types")
        .acting_as(&superadmin)
        .form(form("Records", "records"))
        .await
        .assert_redirect_to("/family/item-types");
    assert_eq!(names(&family).await?, ["Books", "Records"]);

    Ok(())
}

#[laravel::test]
async fn a_new_type_goes_last_with_a_field_for_the_name(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let (family, sam) = space_with_manager("famille", Locale::Fr).await?;
    let (club, kim) = space_with_manager("club", Locale::En).await?;
    app.get("/club/item-types")
        .acting_as(&kim)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Spaces/ItemTypes/Index")
        .has_count("types", 0)
        .equals(
            "links",
            json!({ "create": "/club/item-types/create", "order": "/club/item-types/order" }),
        );

    for (address, name) in [("records", "Records"), ("journal", "Journal")] {
        let created = app
            .post("/club/item-types")
            .acting_as(&kim)
            .form(form(name, address))
            .await;
        created.assert_redirect_to("/club/item-types");
        app.get("/club/item-types")
            .acting_as(&kim)
            .with_cookies_from(&created)
            .await
            .assert_inertia()
            .flash("toast", "The item type was created.");
    }
    let mut french = form("Livres", "livres");
    french.push(("gender", "masculine"));
    app.post("/famille/types-d-items")
        .acting_as(&sam)
        .form(french)
        .await
        .assert_redirect_to("/famille/types-d-items");

    let records = item_types::all(&club).await?.remove(0);
    app.get("/club/item-types")
        .acting_as(&kim)
        .await
        .assert_inertia()
        .has_count("types", 2)
        .equals(
            "types.0",
            json!({
                "id": records.id,
                "name": "Records",
                "address": "records",
                "icon": "book",
                "fields": 1,
                "link": format!("/club/item-types/{}", records.id),
                "fieldsLink": format!("/club/item-types/{}/fields", records.id),
            }),
        )
        .equals("types.1.name", "Journal");
    for (space, expected) in [(&club, ("Name", "name")), (&family, ("Nom", "nom"))] {
        let item_type = item_types::all(space).await?.remove(0);
        let places = space
            .run(async {
                FieldPlace::query()
                    .filter(FieldPlace::item_type_id.eq(item_type.id))
                    .with(FieldPlace::field)
                    .get()
                    .await
            })
            .await?;
        let [place] = places.as_slice() else {
            panic!("a new type has a single field: {places:?}");
        };
        assert_eq!((place.field.name.as_str(), place.field.address.as_str()), expected);
        assert_eq!(
            (place.field.kind, place.required, place.position),
            (FieldKind::Text, true, 1)
        );
    }

    Ok(())
}

#[laravel::test]
async fn only_a_space_in_french_asks_for_the_gender(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let (family, sam) = space_with_manager("famille", Locale::Fr).await?;
    let (club, kim) = space_with_manager("club", Locale::En).await?;
    let with_gender = |gender| [form("Figurines", "figurines"), vec![("gender", gender)]].concat();

    for (path, user, asks) in [
        ("/famille/types-d-items/creer", &sam, true),
        ("/club/item-types/create", &kim, false),
    ] {
        app.get(path)
            .acting_as(user)
            .await
            .assert_ok()
            .assert_inertia()
            .component("Spaces/ItemTypes/Create")
            .equals("hasGender", asks);
    }
    for form in [form("Figurines", "figurines"), with_gender("neuter")] {
        app.post("/famille/types-d-items")
            .acting_as(&sam)
            .form(form)
            .await
            .assert_invalid(&["gender"]);
    }
    app.post("/famille/types-d-items")
        .acting_as(&sam)
        .form(with_gender("feminine"))
        .await
        .assert_redirect_to("/famille/types-d-items");
    app.post("/club/item-types")
        .acting_as(&kim)
        .form(with_gender("feminine"))
        .await
        .assert_redirect_to("/club/item-types");

    assert_eq!(item_types::all(&family).await?[0].gender, Some(Gender::Feminine));
    assert_eq!(item_types::all(&club).await?[0].gender, None);

    Ok(())
}

#[laravel::test]
async fn a_change_of_language_keeps_the_gender_or_asks_for_it_at_the_next_change() -> laravel::Result<()> {
    let app = create_committing("test_item_types_language");

    app.scope(async || {
        rebuild_database(&app).await;
        install(Locale::En).await?;
        let (club, sam) = space_with_manager("club", Locale::En).await?;
        let books = create(&sam, &club, "Books").await?;
        let speak = async |language: &str| {
            let settings = if language == "fr" { "settings" } else { "reglages" };
            app.put(format!("/club/{settings}"))
                .acting_as(&sam)
                .form([("name", "Club"), ("language", language)])
                .await
                .assert_redirect();
            assert_eq!(Space::find_or_fail(club.id).await.unwrap().language.code(), language);
        };
        let gender = async || {
            item_types::find(&club, books.id)
                .await
                .map(|item_type| item_type.unwrap().gender)
        };

        speak("fr").await;
        let page = format!("/club/types-d-items/{}", books.id);
        app.get(&page)
            .acting_as(&sam)
            .await
            .assert_ok()
            .assert_inertia()
            .component("Spaces/ItemTypes/Edit")
            .equals("hasGender", true)
            .equals("itemType.gender", Value::Null);
        app.put(&page)
            .acting_as(&sam)
            .form(form("Livres", "livres"))
            .await
            .assert_invalid(&["gender"]);
        app.put(&page)
            .acting_as(&sam)
            .form([form("Livres", "livres"), vec![("gender", "masculine")]].concat())
            .await
            .assert_redirect_to("/club/types-d-items");
        assert_eq!(gender().await?, Some(Gender::Masculine));

        speak("en").await;
        app.put(format!("/club/item-types/{}", books.id))
            .acting_as(&sam)
            .form(form("Books", "books"))
            .await
            .assert_redirect_to("/club/item-types");
        assert_eq!(gender().await?, Some(Gender::Masculine));

        Ok(())
    })
    .await
}

#[laravel::test]
async fn invalid_choices_are_refused(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let (club, sam) = space_with_manager("club", Locale::En).await?;
    let send = async |form: Vec<(&str, &str)>| app.post("/club/item-types").acting_as(&sam).form(form).await;
    let too_long = "é".repeat(101);

    send(vec![])
        .await
        .assert_invalid(&["plural_name", "singular_name", "address", "icon"]);
    for name in ["Two\nlines", &too_long] {
        send(vec![
            ("plural_name", name),
            ("singular_name", name),
            ("address", "books"),
            ("icon", "unknown"),
        ])
        .await
        .assert_invalid(&["plural_name", "singular_name", "icon"]);
    }
    let long = "a".repeat(41);
    for address in ["a", "-books", "books-", "bédés", "my books", "a/b", &long] {
        send(form("Books", address)).await.assert_invalid(&["address"]);
    }
    assert!(names(&club).await?.is_empty());

    let (longest_name, longest_address) = ("é".repeat(100), "a".repeat(40));
    send(form(&longest_name, &longest_address))
        .await
        .assert_redirect_to("/club/item-types");
    send(form("Compact discs", "CD"))
        .await
        .assert_redirect_to("/club/item-types");
    assert_eq!(item_types::all(&club).await?[1].address, "cd");

    Ok(())
}

#[laravel::test]
async fn an_address_is_taken_in_its_space_only(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let (family, sam) = space_with_manager("family", Locale::En).await?;
    let (club, kim) = space_with_manager("club", Locale::En).await?;
    create(&sam, &family, "Books").await?;
    create(&kim, &club, "Books").await?;
    let records = create(&sam, &family, "Records").await?;
    let taken = [("address", "Another item type has this address.")];

    app.post("/family/item-types")
        .acting_as(&sam)
        .form(form("Novels", "books"))
        .await
        .assert_invalid_messages(&taken);
    let page = format!("/family/item-types/{}", records.id);
    app.put(&page)
        .acting_as(&sam)
        .form(form("Records", "books"))
        .await
        .assert_invalid_messages(&taken);
    app.put(&page)
        .acting_as(&sam)
        .form(form("Vinyl", "records"))
        .await
        .assert_redirect_to("/family/item-types");

    assert_eq!(names(&family).await?, ["Books", "Vinyl"]);

    Ok(())
}

#[laravel::test]
async fn simultaneous_creations_never_share_an_address_or_a_place() -> laravel::Result<()> {
    let app = create_committing("test_item_types_creation");

    app.scope(async || {
        rebuild_database(&app).await;
        install(Locale::En).await?;
        let (family, sam) = space_with_manager("family", Locale::En).await?;
        let kim = User::factory().create().await?;
        memberships::add(&kim, &family, Role::Manager).await?;
        let send = async |user: &User, address: &str| {
            app.post("/family/item-types")
                .acting_as(user)
                .form(form("Books", address))
                .await
        };

        for round in 0..5 {
            let address = format!("books-{round}");
            let (first, second) = task::join!(send(&sam, &address), send(&kim, &address));
            let (won, lost) = if first.header("location") == Some("/family/item-types") {
                (first, second)
            } else {
                (second, first)
            };
            won.assert_redirect_to("/family/item-types");
            lost.assert_invalid_messages(&[("address", "Another item type has this address.")]);

            let (one, two) = (format!("one-{round}"), format!("two-{round}"));
            let (first, second) = task::join!(send(&sam, &one), send(&kim, &two));
            first.assert_redirect_to("/family/item-types");
            second.assert_redirect_to("/family/item-types");
        }

        let positions: Vec<_> = item_types::all(&family)
            .await?
            .into_iter()
            .map(|item_type| item_type.position)
            .collect();
        assert_eq!(positions, (1..=15).collect::<Vec<_>>());

        Ok(())
    })
    .await
}

#[laravel::test]
async fn simultaneous_changes_never_give_the_same_address() -> laravel::Result<()> {
    let app = create_committing("test_item_types_change");

    app.scope(async || {
        rebuild_database(&app).await;
        let (family, sam) = space_with_manager("family", Locale::En).await?;
        let (books, records) = (
            create(&sam, &family, "Books").await?,
            create(&sam, &family, "Records").await?,
        );

        let (first, second) = task::try_join!(
            item_types::change(&sam, &family, books.id, choices("Books", "things")),
            item_types::change(&sam, &family, records.id, choices("Records", "things")),
        )?;

        assert!(
            matches!(
                (first, second),
                (Ok(()), Err(Refused::Taken)) | (Err(Refused::Taken), Ok(()))
            ),
            "{first:?}, {second:?}"
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_order_is_saved(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let (family, sam) = space_with_manager("family", Locale::En).await?;
    let mut ids = Vec::new();
    for name in ["Books", "Records", "Games", "Movies"] {
        ids.push(create(&sam, &family, name).await?.id);
    }
    let before = journal(&family).await?.len();
    let save = async |types: Value| {
        app.put("/family/item-types/order")
            .acting_as(&sam)
            .json(json!({ "types": types }))
            .await
    };

    save(json!([ids[2], ids[0], ids[3], ids[1]])).await.assert_status(204);
    app.get("/family/item-types")
        .acting_as(&sam)
        .await
        .assert_inertia()
        .equals("types.0.name", "Games")
        .equals("types.1.name", "Books")
        .equals("types.2.name", "Movies")
        .equals("types.3.name", "Records");

    // The page was open while someone deleted a type and created another: the unknown one goes last...
    save(json!([ids[3], str::ulid(), ids[2], ids[3]]))
        .await
        .assert_status(204);
    assert_eq!(names(&family).await?, ["Movies", "Games", "Books", "Records"]);

    save(json!(["books"])).await.assert_invalid(&["types.0"]);
    assert_eq!(journal(&family).await?.len(), before);

    Ok(())
}

#[laravel::test]
async fn simultaneous_orders_never_mix() -> laravel::Result<()> {
    let app = create_committing("test_item_types_order");

    app.scope(async || {
        rebuild_database(&app).await;
        let (family, sam) = space_with_manager("family", Locale::En).await?;
        let mut ids = Vec::new();
        for name in ["A1", "B2", "C3", "D4", "E5"] {
            ids.push(create(&sam, &family, name).await?.id);
        }
        // Each order moves two types that the other leaves alone...
        let (mut first, mut last) = (ids.clone(), ids.clone());
        first.swap(0, 1);
        last.swap(3, 4);

        for round in 0..5 {
            item_types::reorder(&family, &ids).await?;
            let name = format!("New{round}");
            let (_, _, new) = task::try_join!(
                item_types::reorder(&family, &first),
                item_types::reorder(&family, &last),
                create(&sam, &family, &name),
            )?;

            let types = item_types::all(&family).await?;
            let order: Vec<_> = types.iter().map(|item_type| item_type.id).collect();
            assert!(order[..5] == first || order[..5] == last, "{order:?}");
            assert_eq!(order[5], new.id);
            let positions: Vec<_> = types.iter().map(|item_type| item_type.position).collect();
            assert_eq!(positions, [1, 2, 3, 4, 5, 6]);
            item_types::delete(&sam, &family, new.id).await?.unwrap();
        }

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_deleted_type_takes_its_fields_with_it(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let (family, sam) = space_with_manager("family", Locale::En).await?;
    let books = create(&sam, &family, "Books").await?;
    let records = create(&sam, &family, "Records").await?;

    let page = format!("/family/item-types/{}", books.id);
    let deleted = app.delete(&page).acting_as(&sam).await;
    deleted.assert_redirect_to("/family/item-types");
    app.get("/family/item-types")
        .acting_as(&sam)
        .with_cookies_from(&deleted)
        .await
        .assert_inertia()
        .flash("toast", "The item type was deleted.");

    let (fields, places) = family
        .run(async {
            Ok::<_, laravel::Error>((
                Field::query().pluck(Field::item_type_id).await?,
                FieldPlace::query().pluck(FieldPlace::item_type_id).await?,
            ))
        })
        .await?;
    assert_eq!((fields, places), (vec![Some(records.id)], vec![records.id]));

    // Someone else still has the type on their screen...
    for method in [Method::GET, Method::PUT, Method::DELETE] {
        let answer = app
            .request(method, &page)
            .acting_as(&sam)
            .form(form("Novels", "novels"))
            .await;
        answer.assert_redirect_to("/family/item-types");
        app.get("/family/item-types")
            .acting_as(&sam)
            .with_cookies_from(&answer)
            .await
            .assert_inertia()
            .flash("toast", "This item type no longer exists.");
    }
    assert_eq!(names(&family).await?, ["Records"]);

    Ok(())
}

#[laravel::test]
async fn a_space_never_reaches_the_types_of_another() -> laravel::Result<()> {
    let app = create_committing("test_item_types_isolation");

    app.scope(async || {
        rebuild_database(&app).await;
        install(Locale::En).await?;
        let (family, sam) = space_with_manager("family", Locale::En).await?;
        let club = create!(Space::factory() { address: "club", language: Locale::En }).await?;
        memberships::add(&sam, &club, Role::Manager).await?;
        let books = create(&sam, &family, "Books").await?;
        let (atlas, records) = (
            create(&sam, &club, "Atlas").await?,
            create(&sam, &club, "Records").await?,
        );

        app.get("/club/item-types")
            .acting_as(&sam)
            .await
            .assert_inertia()
            .has_count("types", 2)
            .equals("types.0.name", "Atlas")
            .equals("types.0.fields", 1);
        let theirs = format!("/club/item-types/{}", books.id);
        for method in [Method::GET, Method::PUT, Method::DELETE] {
            app.request(method, &theirs)
                .acting_as(&sam)
                .form(form("Stolen", "stolen"))
                .await
                .assert_redirect_to("/club/item-types");
        }
        app.put("/club/item-types/order")
            .acting_as(&sam)
            .json(json!({ "types": [records.id, books.id, atlas.id] }))
            .await
            .assert_status(204);

        assert_eq!(names(&club).await?, ["Records", "Atlas"]);
        let [kept] = item_types::all(&family).await?.try_into().unwrap();
        assert_eq!((kept.plural_name.as_str(), kept.position), ("Books", 1));
        let refused = club
            .run(async {
                create!(FieldPlace {
                    item_type_id: books.id,
                    field_id: str::ulid(),
                    position: 1,
                    required: false
                })
                .await
            })
            .await;
        assert!(laravel::db::is_foreign_key_violation(&refused.unwrap_err()));

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_journal_tells_what_happened_to_a_type(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let (family, sam) = space_with_manager("famille", Locale::Fr).await?;
    let livres = Choices {
        singular_name: "Livre".to_owned(),
        gender: Some(Gender::Masculine),
        ..choices("Livres", "livres")
    };
    let id = item_types::create(&sam, &family, livres.clone()).await?.unwrap().id;
    // Saved without a change, it writes nothing...
    item_types::change(&sam, &family, id, livres.clone()).await?.unwrap();
    let changed = Choices {
        icon: "library".to_owned(),
        address: "romans".to_owned(),
        ..livres
    };
    item_types::change(&sam, &family, id, changed).await?.unwrap();
    item_types::delete(&sam, &family, id).await?.unwrap();

    let details = |details: Value| details;
    app.get("/famille/journal")
        .acting_as(&sam)
        .await
        .assert_inertia()
        .has_count("entries", 3)
        .equals("entries.0.what", "Type d'items supprimé")
        .equals(
            "entries.0.details",
            json!([{ "label": "Nom", "value": "Livres" }, { "label": "Adresse", "value": "romans" }]),
        )
        .equals("entries.1.what", "Type d'items modifié")
        .equals(
            "entries.1.details",
            details(json!([
                { "label": "Nom", "value": "Livres" },
                { "label": "Adresse", "value": "livres → romans" },
                { "label": "Icône", "value": "Livre → Bibliothèque" },
            ])),
        )
        .equals("entries.2.what", "Type d'items créé")
        .equals(
            "entries.2.details",
            details(json!([
                { "label": "Nom", "value": "Livres" },
                { "label": "Nom au singulier", "value": "Livre" },
                { "label": "Adresse", "value": "livres" },
                { "label": "Genre grammatical", "value": "Masculin" },
                { "label": "Icône", "value": "Livre" },
            ])),
        );

    Ok(())
}

#[laravel::test]
async fn every_icon_has_a_drawing(_app: Application) {
    let drawings = sources("resources/js/lib", &["ts"]);

    for icon in icons::all() {
        let name = icon.name;
        assert!(
            drawings.contains(&format!("    {name}: ")) || drawings.contains(&format!("    '{name}': ")),
            "add `{name}` to resources/js/lib/icons.ts"
        );
    }
}

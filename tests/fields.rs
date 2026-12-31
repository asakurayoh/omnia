use app::actions::item_types::fields::{self, Choices, Refused};
use app::actions::{item_types, memberships};
use app::models::{Field, FieldKind, FieldPlace, ItemType, Role, Settings, Space, User};
use app::support::locale::Locale;
use app::testing::{create_committing, install, journal, rebuild_database, routes};
use laravel::http::Method;
use laravel::model::create;
use laravel::str::{self, Ulid};
use laravel::task;
use serde_json::Value;
use tenancy::testing::prelude::*;

const TAKEN: [(&str, &str); 1] = [("address", "of “books” has this address. Choose another one.")];

/// A space with this language, its manager, and a type which has only the field for the name.
async fn space_with_type(address: &str, language: Locale) -> laravel::Result<(Space, User, ItemType)> {
    let space = create!(Space::factory() { address: address, language: language }).await?;
    let sam = create!(User::factory() { name: "Sam" }).await?;
    memberships::add(&sam, &space, Role::Manager).await?;
    let books = create_type(&sam, &space, "books").await?;

    Ok((space, sam, books))
}

async fn create_type(by: &User, space: &Space, address: &str) -> laravel::Result<ItemType> {
    let choices = item_types::Choices {
        plural_name: address.to_owned(),
        singular_name: address.to_owned(),
        address: address.to_owned(),
        gender: None,
        icon: "book".to_owned(),
    };

    Ok(item_types::create(by, space, choices).await?.unwrap())
}

fn choices(address: &str) -> Choices {
    Choices {
        name: address.to_owned(),
        address: address.to_owned(),
        help: None,
        settings: Settings::default(),
    }
}

async fn add(by: &User, space: &Space, item_type: &ItemType, address: &str) -> laravel::Result<Ulid> {
    fields::add(by, space, item_type.id, FieldKind::Text, choices(address), false)
        .await?
        .unwrap();

    Ok(places(space, item_type).await?.pop().unwrap().field_id)
}

async fn places(space: &Space, item_type: &ItemType) -> laravel::Result<Vec<FieldPlace>> {
    Ok(fields::all(space, item_type.id).await?.unwrap().1)
}

async fn addresses(space: &Space, item_type: &ItemType) -> laravel::Result<Vec<String>> {
    let places = places(space, item_type).await?;

    Ok(places.into_iter().map(|place| place.field.address.clone()).collect())
}

fn list(space: &str, item_type: &ItemType) -> String {
    format!("/{space}/item-types/{}/fields", item_type.id)
}

fn form<'a>(kind: &'a str, address: &'a str, others: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    [&[("name", "Field"), ("address", address), ("kind", kind)], others].concat()
}

#[laravel::test]
async fn only_managers_and_visitors_open_the_pages(app: Application) -> laravel::Result<()> {
    let superadmin = install(Locale::En).await?;
    let (family, sam, books) = space_with_type("family", Locale::En).await?;
    let isbn = add(&sam, &family, &books, "isbn").await?;
    let pages: Vec<_> = routes(&app)
        .await?
        .into_iter()
        .filter(|(_, uri)| uri.contains("{type}/"))
        .map(|(method, uri)| {
            let path = uri
                .replace("{tenant}", "family")
                .replace("{type}", &books.id.to_string())
                .replace("{field}", &isbn.to_string());
            (method, path)
        })
        .collect();
    assert_eq!(pages.len(), 20, "{pages:?}");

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
    }
    let page = list("family", &books);
    app.get(&page).acting_as(&superadmin).await.assert_not_found();
    assert_eq!(addresses(&family, &books).await?, ["name", "isbn"]);

    app.post(format!("/admin/spaces/{}/visit", family.id))
        .acting_as(&superadmin)
        .await
        .assert_redirect_to("/family");
    for path in [page.clone(), format!("{page}/create"), format!("{page}/{isbn}")] {
        app.get(path).acting_as(&superadmin).await.assert_ok();
    }
    app.post(&page)
        .acting_as(&superadmin)
        .form(form("year", "year", &[]))
        .await
        .assert_redirect_to(&page);
    app.put(format!("{page}/{isbn}"))
        .acting_as(&superadmin)
        .form(form("text", "barcode", &[]))
        .await
        .assert_redirect_to(&page);
    app.put(format!("{page}/order"))
        .acting_as(&superadmin)
        .json(json!({ "fields": [isbn] }))
        .await
        .assert_status(204);
    assert_eq!(addresses(&family, &books).await?, ["barcode", "name", "year"]);
    app.delete(format!("{page}/{isbn}"))
        .acting_as(&superadmin)
        .await
        .assert_redirect_to(&page);
    assert_eq!(addresses(&family, &books).await?, ["name", "year"]);

    Ok(())
}

#[laravel::test]
async fn each_kind_keeps_only_its_own_settings(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let (_, sam, books) = space_with_type("family", Locale::En).await?;
    let page = list("family", &books);
    app.get(format!("{page}/create"))
        .acting_as(&sam)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Spaces/Fields/Create")
        .has_count("kinds", 8)
        .equals("kinds.0.value", "text")
        .equals("kinds.0.longest", 255);

    let everything = [
        ("required", "1"),
        ("help", "Look at the back.\nIt is small."),
        ("max_length", "100"),
        ("format", "isbn"),
        ("decimals", "2"),
        ("minimum", "-1.50"),
        ("maximum", "999999999999999"),
        ("several", "1"),
    ];
    let length = json!({ "label": "Maximum length", "value": "100" });
    let cases = [
        ("text", "Text", json!([length, { "label": "Format", "value": "ISBN" }])),
        ("long_text", "Long text", json!([length])),
        (
            "number",
            "Number",
            json!([
                { "label": "Decimals", "value": "2" },
                { "label": "Minimum", "value": "-1.5" },
                { "label": "Maximum", "value": "999999999999999" },
            ]),
        ),
        ("year", "Year", json!([])),
        ("date", "Date", json!([])),
        ("duration", "Duration", json!([])),
        ("link", "Link", json!([{ "label": "Several values", "value": "Yes" }])),
        ("yes_no", "Yes/no", json!([])),
    ];
    for (index, (kind, title, settings)) in cases.into_iter().enumerate() {
        let address = kind.replace('_', "-");
        app.post(&page)
            .acting_as(&sam)
            .form(form(kind, &address, &everything))
            .await
            .assert_redirect_to(&page);
        let row = format!("fields.{}", index + 1);
        app.get(&page)
            .acting_as(&sam)
            .await
            .assert_inertia()
            .component("Spaces/Fields/Index")
            .equals(&format!("{row}.kind"), title)
            .equals(&format!("{row}.settings"), settings)
            .equals(&format!("{row}.required"), kind != "yes_no");
    }

    Ok(())
}

#[laravel::test]
async fn a_field_without_choices_gets_the_usual_ones(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let (family, sam, books) = space_with_type("family", Locale::En).await?;
    let page = list("family", &books);
    for kind in ["text", "number", "link"] {
        // An empty field of a form...
        let empty = [("max_length", ""), ("format", ""), ("minimum", ""), ("help", "")];
        app.post(&page)
            .acting_as(&sam)
            .form(form(kind, kind, &empty))
            .await
            .assert_redirect_to(&page);
    }

    let places = places(&family, &books).await?;
    assert_eq!(places[1].field.settings, Settings::default());
    assert_eq!((places[1].required, &places[1].field.help), (false, &None));
    assert_eq!(places[2].field.settings.decimals, Some(0));
    assert_eq!(places[3].field.settings.several, Some(false));

    Ok(())
}

#[laravel::test]
async fn the_kind_never_changes(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let (family, sam, books) = space_with_type("family", Locale::En).await?;
    let pages = add(&sam, &family, &books, "pages").await?;
    let page = format!("{}/{pages}", list("family", &books));

    let settings = [("max_length", "20"), ("decimals", "2"), ("minimum", "nothing")];
    app.put(&page)
        .acting_as(&sam)
        .form(form("number", "pages", &settings))
        .await
        .assert_redirect_to(list("family", &books));
    // The rules are those of its own kind too...
    app.put(&page)
        .acting_as(&sam)
        .form(form("long_text", "pages", &[("max_length", "256")]))
        .await
        .assert_invalid(&["max_length"]);

    let field = places(&family, &books).await?.pop().unwrap().field.clone();
    assert_eq!(field.kind, FieldKind::Text);
    assert_eq!(
        field.settings,
        Settings {
            max_length: Some(20),
            ..Settings::default()
        }
    );
    app.get(&page)
        .acting_as(&sam)
        .await
        .assert_inertia()
        .component("Spaces/Fields/Edit")
        .has_count("kinds", 1)
        .equals("kinds.0.value", "text")
        .equals("field.maxLength", 20);

    Ok(())
}

#[laravel::test]
async fn invalid_choices_are_refused_under_their_control(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let (family, sam, books) = space_with_type("family", Locale::En).await?;
    let page = list("family", &books);
    let send = async |form: Vec<(&str, &str)>| app.post(&page).acting_as(&sam).form(form).await;

    send(vec![]).await.assert_invalid(&["name", "address", "kind"]);
    send(form("color", "color", &[])).await.assert_invalid(&["kind"]);
    let (long_name, long_help) = ("é".repeat(101), "é".repeat(501));
    for (name, help) in [("Two\nlines", "\u{7}"), (&long_name, &long_help)] {
        send(vec![("name", name), ("address", "a"), ("kind", "date"), ("help", help)])
            .await
            .assert_invalid(&["name", "help"]);
    }
    let long_address = "a".repeat(41);
    for address in ["-a", "a-", "é", "a b", "a/b", &long_address] {
        send(form("date", address, &[])).await.assert_invalid(&["address"]);
    }

    let above = "The minimum can't be above the maximum.";
    let decimals = "This number has more decimals than the field accepts.";
    let digits = "Use 15 digits at most.";
    let comma = "Write the number without a comma. Decimals come after a point.";
    for (kind, settings, control, message) in [
        (
            "text",
            vec![("max_length", "256")],
            "max_length",
            "Enter a number from 1 to 255.",
        ),
        (
            "text",
            vec![("max_length", "0")],
            "max_length",
            "Enter a number from 1 to 255.",
        ),
        ("text", vec![("max_length", "ten")], "max_length", "Enter a number."),
        ("text", vec![("format", "color")], "format", "Choose a format."),
        (
            "long_text",
            vec![("max_length", "10001")],
            "max_length",
            "Enter a number from 1 to 10000.",
        ),
        (
            "number",
            vec![("decimals", "5")],
            "decimals",
            "Choose from 0 to 4 decimals.",
        ),
        (
            "number",
            vec![("decimals", "-1")],
            "decimals",
            "Choose from 0 to 4 decimals.",
        ),
        ("number", vec![("minimum", "2"), ("maximum", "1")], "minimum", above),
        ("number", vec![("minimum", "1.5")], "minimum", decimals),
        (
            "number",
            vec![("decimals", "1"), ("maximum", "1.25")],
            "maximum",
            decimals,
        ),
        ("number", vec![("maximum", "1234567890123456")], "maximum", digits),
        (
            "number",
            vec![("decimals", "4"), ("minimum", "-123456789012.3456")],
            "minimum",
            digits,
        ),
        ("number", vec![("minimum", "1e5")], "minimum", "Enter a number."),
        ("number", vec![("maximum", ".")], "maximum", "Enter a number."),
        ("number", vec![("maximum", "1,000")], "maximum", comma),
        ("long_text", vec![("max_length", "10,000")], "max_length", comma),
        (
            "text",
            vec![("max_length", "1.5")],
            "max_length",
            "Enter a whole number.",
        ),
        (
            "text",
            vec![("format", "isbn"), ("max_length", "9")],
            "max_length",
            "An ISBN has at least 10 characters.",
        ),
    ] {
        send(form(kind, "a", &settings))
            .await
            .assert_invalid_messages(&[(control, message)]);
    }
    assert_eq!(addresses(&family, &books).await?, ["name"]);

    let limits = [("decimals", "1"), ("minimum", "1.50"), ("maximum", "1.5")];
    send(form("number", "a", &limits)).await.assert_redirect_to(&page);
    let longest = [("max_length", "10000")];
    send(form("long_text", "Notes", &longest))
        .await
        .assert_redirect_to(&page);
    assert_eq!(addresses(&family, &books).await?, ["name", "a", "notes"]);

    Ok(())
}

#[laravel::test]
async fn numbers_follow_the_language_of_the_space(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let (family, sam, livres) = space_with_type("famille", Locale::Fr).await?;
    let page = format!("/famille/types-d-items/{}/champs", livres.id);
    let limits = [("decimals", "2"), ("minimum", "−,50"), ("maximum", "1 000.25")];

    app.post(&page)
        .acting_as(&sam)
        .form(form("number", "prix", &limits))
        .await
        .assert_redirect_to(&page);

    // The page itself writes the limit with a space...
    app.post(&page)
        .acting_as(&sam)
        .form(form("long_text", "resume", &[("max_length", "10 000")]))
        .await
        .assert_redirect_to(&page);

    let summary = places(&family, &livres).await?.pop().unwrap();
    assert_eq!(summary.field.settings.max_length, Some(10_000));
    let price = places(&family, &livres).await?.remove(1);
    app.get(format!("{page}/{}", price.field_id))
        .acting_as(&sam)
        .await
        .assert_inertia()
        .equals("field.minimum", "-0,5")
        .equals("field.maximum", "1000,25")
        .equals("kinds.0.title", "Nombre");
    app.get(&page).acting_as(&sam).await.assert_inertia().equals(
        "fields.1.settings",
        json!([
            { "label": "Décimales", "value": "2" },
            { "label": "Minimum", "value": "-0,5" },
            { "label": "Maximum", "value": "1000,25" },
        ]),
    );

    Ok(())
}

#[laravel::test]
async fn an_address_is_taken_in_its_type_only(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let (family, sam, books) = space_with_type("family", Locale::En).await?;
    let records = create_type(&sam, &family, "records").await?;
    let year = add(&sam, &family, &books, "year").await?;
    let page = list("family", &books);

    app.post(&page)
        .acting_as(&sam)
        .form(form("year", "year", &[]))
        .await
        .assert_invalid_messages(&TAKEN);
    app.put(format!("{page}/{year}"))
        .acting_as(&sam)
        .form(form("text", "name", &[]))
        .await
        .assert_invalid_messages(&TAKEN);
    app.put(format!("{page}/{year}"))
        .acting_as(&sam)
        .form(form("text", "year", &[]))
        .await
        .assert_redirect_to(&page);
    app.post(list("family", &records))
        .acting_as(&sam)
        .form(form("year", "year", &[]))
        .await
        .assert_redirect_to(list("family", &records));

    // Two fields can have the same name...
    app.post(&page)
        .acting_as(&sam)
        .form(form("year", "other-year", &[]))
        .await
        .assert_redirect_to(&page);
    let names: Vec<_> = places(&family, &books)
        .await?
        .iter()
        .map(|place| place.field.name.clone())
        .collect();
    assert_eq!(names, ["Name", "Field", "Field"]);

    Ok(())
}

#[laravel::test]
async fn the_field_for_the_name_is_like_any_other(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let (family, sam, books) = space_with_type("family", Locale::En).await?;
    let page = list("family", &books);
    let name = places(&family, &books).await?.pop().unwrap().field_id;
    let toast = async |response: laravel::testing::TestResponse, message: &str| {
        response.assert_redirect_to(&page);
        app.get(&page)
            .acting_as(&sam)
            .with_cookies_from(&response)
            .await
            .assert_inertia()
            .flash("toast", message);
    };

    let title = [("name", "Title"), ("address", "title")];
    let changed = app.put(format!("{page}/{name}")).acting_as(&sam).form(title).await;
    toast(changed, "The field was changed.").await;
    let place = places(&family, &books).await?.pop().unwrap();
    assert_eq!((place.field.name.as_str(), place.required), ("Title", false));

    let refused = app.delete(format!("{page}/{name}")).acting_as(&sam).await;
    toast(
        refused,
        "This field stays: it is the only one of books. An item type keeps at least one.",
    )
    .await;
    assert_eq!(addresses(&family, &books).await?, ["title"]);

    add(&sam, &family, &books, "isbn").await?;
    let deleted = app.delete(format!("{page}/{name}")).acting_as(&sam).await;
    toast(deleted, "The field was deleted.").await;
    assert_eq!(addresses(&family, &books).await?, ["isbn"]);
    let left = family.run(async { Field::query().count().await }).await?;
    assert_eq!(left, 1);

    // Someone else still has it on their screen...
    for method in [Method::GET, Method::PUT, Method::DELETE] {
        let gone = app
            .request(method, format!("{page}/{name}"))
            .acting_as(&sam)
            .form(title)
            .await;
        toast(gone, "This field no longer exists.").await;
    }

    Ok(())
}

#[laravel::test]
async fn a_type_that_is_gone_leads_back_to_the_list_of_types(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let (family, sam, books) = space_with_type("family", Locale::En).await?;
    let name = places(&family, &books).await?.pop().unwrap().field_id;
    item_types::delete(&sam, &family, books.id).await?.unwrap();
    let page = list("family", &books);

    for (method, path) in [
        (Method::GET, page.clone()),
        (Method::POST, page.clone()),
        (Method::GET, format!("{page}/create")),
        (Method::GET, format!("{page}/{name}")),
        (Method::PUT, format!("{page}/{name}")),
        (Method::DELETE, format!("{page}/{name}")),
    ] {
        app.request(method, path)
            .acting_as(&sam)
            .form(form("text", "isbn", &[]))
            .await
            .assert_redirect_to("/family/item-types");
    }

    Ok(())
}

#[laravel::test]
async fn the_order_is_saved(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let (family, sam, books) = space_with_type("family", Locale::En).await?;
    let (isbn, year) = (
        add(&sam, &family, &books, "isbn").await?,
        add(&sam, &family, &books, "year").await?,
    );
    let before = journal(&family).await?.len();
    let page = list("family", &books);
    let save = async |fields: Value| {
        app.put(format!("{page}/order"))
            .acting_as(&sam)
            .json(json!({ "fields": fields }))
            .await
    };

    // The page was open while someone added the field for the name, which it doesn't know...
    save(json!([year, str::ulid(), isbn])).await.assert_status(204);
    app.get(&page)
        .acting_as(&sam)
        .await
        .assert_inertia()
        .equals("fields.0.id", year.to_string())
        .equals("fields.1.id", isbn.to_string())
        .equals("fields.2.name", "Name");

    save(json!(["isbn"])).await.assert_invalid(&["fields.0"]);
    assert_eq!(journal(&family).await?.len(), before);

    Ok(())
}

#[laravel::test]
async fn simultaneous_saves_never_share_an_address_or_a_place() -> laravel::Result<()> {
    let app = create_committing("test_fields_addresses");

    app.scope(async || {
        rebuild_database(&app).await;
        install(Locale::En).await?;
        let (family, sam, books) = space_with_type("family", Locale::En).await?;
        let kim = User::factory().create().await?;
        memberships::add(&kim, &family, Role::Manager).await?;
        let page = list("family", &books);
        let send =
            async |user: &User, address: &str| app.post(&page).acting_as(user).form(form("text", address, &[])).await;

        for round in 0..5 {
            let address = format!("same-{round}");
            let (first, second) = task::join!(send(&sam, &address), send(&kim, &address));
            let (won, lost) = if first.header("location") == Some(page.as_str()) {
                (first, second)
            } else {
                (second, first)
            };
            won.assert_redirect_to(&page);
            lost.assert_invalid_messages(&TAKEN);

            let (one, two) = (format!("one-{round}"), format!("two-{round}"));
            let (first, second) = task::join!(send(&sam, &one), send(&kim, &two));
            first.assert_redirect_to(&page);
            second.assert_redirect_to(&page);
        }
        let saved = places(&family, &books).await?;
        let positions: Vec<_> = saved.iter().map(|place| place.position).collect();
        assert_eq!(positions, (1..=16).collect::<Vec<_>>());

        let (first, second) = task::try_join!(
            fields::change(
                &sam,
                &family,
                books.id,
                saved[1].field_id,
                choices("wanted"),
                false,
                &[]
            ),
            fields::change(
                &kim,
                &family,
                books.id,
                saved[2].field_id,
                choices("wanted"),
                false,
                &[]
            ),
        )?;
        assert!(
            matches!(
                (&first, &second),
                (Ok(()), Err(Refused::Taken { .. })) | (Err(Refused::Taken { .. }), Ok(()))
            ),
            "{first:?}, {second:?}"
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn simultaneous_orders_never_mix() -> laravel::Result<()> {
    let app = create_committing("test_fields_order");

    app.scope(async || {
        rebuild_database(&app).await;
        let (family, sam, books) = space_with_type("family", Locale::En).await?;
        for address in ["b", "c", "d", "e"] {
            add(&sam, &family, &books, address).await?;
        }
        let ids: Vec<_> = places(&family, &books)
            .await?
            .iter()
            .map(|place| place.field_id)
            .collect();
        // Each order moves two fields that the other leaves alone...
        let (mut first, mut last) = (ids.clone(), ids.clone());
        first.swap(0, 1);
        last.swap(3, 4);

        for _ in 0..5 {
            fields::reorder(&family, books.id, &ids).await?;
            let (_, _, added) = task::try_join!(
                fields::reorder(&family, books.id, &first),
                fields::reorder(&family, books.id, &last),
                fields::add(&sam, &family, books.id, FieldKind::Year, choices("new"), false),
            )?;
            added.unwrap();

            let saved = places(&family, &books).await?;
            let order: Vec<_> = saved.iter().map(|place| place.field_id).collect();
            assert!(order[..5] == first || order[..5] == last, "{order:?}");
            let positions: Vec<_> = saved.iter().map(|place| place.position).collect();
            assert_eq!(positions, [1, 2, 3, 4, 5, 6]);
            fields::remove(&sam, &family, books.id, order[5]).await?.unwrap();
        }

        Ok(())
    })
    .await
}

#[laravel::test]
async fn simultaneous_deletions_leave_a_field() -> laravel::Result<()> {
    let app = create_committing("test_fields_deletion");

    app.scope(async || {
        rebuild_database(&app).await;
        let (family, sam, books) = space_with_type("family", Locale::En).await?;

        for round in 0..5 {
            add(&sam, &family, &books, &format!("other-{round}")).await?;
            let saved = places(&family, &books).await?;
            assert_eq!(saved.len(), 2);

            let (first, second) = task::try_join!(
                fields::remove(&sam, &family, books.id, saved[0].field_id),
                fields::remove(&sam, &family, books.id, saved[1].field_id),
            )?;

            assert!(
                matches!(
                    (&first, &second),
                    (Ok(_), Err(Refused::Last(_))) | (Err(Refused::Last(_)), Ok(_))
                ),
                "{first:?}, {second:?}"
            );
            assert_eq!(places(&family, &books).await?.len(), 1);
        }

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_space_never_reaches_the_fields_of_another() -> laravel::Result<()> {
    let app = create_committing("test_fields_isolation");

    app.scope(async || {
        rebuild_database(&app).await;
        install(Locale::En).await?;
        let (family, sam, books) = space_with_type("family", Locale::En).await?;
        let isbn = add(&sam, &family, &books, "isbn").await?;
        let club = create!(Space::factory() { address: "club", language: Locale::En }).await?;
        memberships::add(&sam, &club, Role::Manager).await?;
        let games = create_type(&sam, &club, "games").await?;

        // Through their type, then through one of ours...
        let theirs = list("club", &books);
        for path in [theirs.clone(), format!("{theirs}/create"), format!("{theirs}/{isbn}")] {
            app.get(path)
                .acting_as(&sam)
                .await
                .assert_redirect_to("/club/item-types");
        }
        app.post(&theirs)
            .acting_as(&sam)
            .form(form("text", "stolen", &[]))
            .await
            .assert_redirect_to("/club/item-types");
        let ours = list("club", &games);
        for method in [Method::GET, Method::PUT, Method::DELETE] {
            app.request(method, format!("{ours}/{isbn}"))
                .acting_as(&sam)
                .form(form("text", "stolen", &[]))
                .await
                .assert_redirect_to(&ours);
        }
        for page in [&theirs, &ours] {
            app.put(format!("{page}/order"))
                .acting_as(&sam)
                .json(json!({ "fields": [isbn] }))
                .await
                .assert_status(204);
        }

        assert_eq!(addresses(&club, &games).await?, ["name"]);
        assert_eq!(addresses(&family, &books).await?, ["name", "isbn"]);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_journal_tells_what_happened_to_a_field(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let (family, sam, livres) = space_with_type("famille", Locale::Fr).await?;
    let price = Choices {
        name: "Prix".to_owned(),
        settings: Settings {
            decimals: Some(2),
            minimum: Some("0.5".parse()?),
            ..Settings::default()
        },
        ..choices("prix")
    };
    fields::add(&sam, &family, livres.id, FieldKind::Number, price.clone(), true)
        .await?
        .unwrap();
    let id = places(&family, &livres).await?.pop().unwrap().field_id;
    // Saved without a change, it writes nothing...
    fields::change(&sam, &family, livres.id, id, price.clone(), true, &[])
        .await?
        .unwrap();
    let changed = Choices {
        help: Some("En dollars".to_owned()),
        settings: Settings {
            minimum: None,
            ..price.settings.clone()
        },
        ..price
    };
    fields::change(&sam, &family, livres.id, id, changed, false, &[])
        .await?
        .unwrap();
    fields::remove(&sam, &family, livres.id, id).await?.unwrap();

    let named = [
        json!({ "label": "Nom", "value": "Prix" }),
        json!({ "label": "Type d'items", "value": "books" }),
    ];
    let with = |others: Value| json!([&named[..], others.as_array().unwrap()].concat());
    app.get("/famille/journal")
        .acting_as(&sam)
        .await
        .assert_inertia()
        // With the creation of the type...
        .has_count("entries", 4)
        .equals("entries.0.what", "Champ supprimé")
        .equals(
            "entries.0.details",
            with(json!([{ "label": "Adresse", "value": "prix" }])),
        )
        .equals("entries.1.what", "Champ modifié")
        .equals(
            "entries.1.details",
            with(json!([
                { "label": "Texte d'aide", "value": "— → En dollars" },
                { "label": "Obligatoire", "value": "Oui → Non" },
                { "label": "Minimum", "value": "0,5 → —" },
            ])),
        )
        .equals("entries.2.what", "Champ ajouté")
        .equals(
            "entries.2.details",
            with(json!([
                { "label": "Adresse", "value": "prix" },
                { "label": "Sorte", "value": "Nombre" },
                { "label": "Obligatoire", "value": "Oui" },
                { "label": "Décimales", "value": "2" },
                { "label": "Minimum", "value": "0,5" },
            ])),
        );

    Ok(())
}

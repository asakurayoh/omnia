use app::actions::item_types::fields::{self, Choices, Refused};
use app::actions::item_types::{self, shared_fields};
use app::actions::memberships;
use app::models::{FieldKind, FieldPlace, ItemType, Role, Settings, Space, User};
use app::support::locale::Locale;
use app::testing::{create_committing, install, journal, rebuild_database, routes};
use laravel::http::Method;
use laravel::model::create;
use laravel::str::{self, Ulid};
use laravel::task;
use laravel::testing::TestResponse;
use serde_json::Value;
use tenancy::testing::prelude::*;

/// A field in a type: its index, whether it is required, its address and its maximum length.
type State = (usize, bool, String, Option<i32>);

/// A space with this language, its manager, and two types which have only the field for the name.
async fn space_with_types(address: &str, language: Locale) -> laravel::Result<(Space, User, ItemType, ItemType)> {
    let space = create!(Space::factory() { address: address, language: language }).await?;
    let sam = create!(User::factory() { name: "Sam" }).await?;
    memberships::add(&sam, &space, Role::Manager).await?;
    let books = create_type(&sam, &space, "Books").await?;
    let records = create_type(&sam, &space, "Records").await?;

    Ok((space, sam, books, records))
}

async fn create_type(by: &User, space: &Space, name: &str) -> laravel::Result<ItemType> {
    let choices = item_types::Choices {
        plural_name: name.to_owned(),
        singular_name: name.to_owned(),
        address: name.to_lowercase(),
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

async fn create_shared(by: &User, space: &Space, address: &str) -> laravel::Result<Ulid> {
    let before: Vec<_> = shared(space).await?;
    shared_fields::create(by, space, FieldKind::Text, choices(address)).await?;

    Ok(shared(space)
        .await?
        .into_iter()
        .find(|id| !before.contains(id))
        .unwrap())
}

async fn add_own(by: &User, space: &Space, item_type: &ItemType, address: &str) -> laravel::Result<Ulid> {
    fields::add(by, space, item_type.id, FieldKind::Text, choices(address), false)
        .await?
        .unwrap();

    Ok(places(space, item_type).await?.pop().unwrap().field_id)
}

async fn add_shared(by: &User, space: &Space, item_type: &ItemType, id: Ulid) -> laravel::Result<()> {
    shared_fields::add(by, space, item_type.id, id, false).await?.unwrap();

    Ok(())
}

async fn shared(space: &Space) -> laravel::Result<Vec<Ulid>> {
    Ok(shared_fields::all(space).await?.iter().map(|field| field.id).collect())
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

fn missing(space: &str, item_type: &ItemType) -> String {
    format!("/{space}/item-types/{}/shared-fields", item_type.id)
}

/// The types that a page names.
fn named(types: &[&ItemType]) -> Value {
    types
        .iter()
        .map(|item_type| json!({ "id": item_type.id, "name": item_type.plural_name }))
        .collect()
}

/// The same types, as the form of the page sends them.
fn known(types: &[&ItemType]) -> Vec<(String, String)> {
    let sent = |item_type: &&ItemType| ("types[]".to_owned(), item_type.id.to_string());

    types.iter().map(sent).collect()
}

fn form(address: &str, others: &[(&str, &str)], types: &[&ItemType]) -> Vec<(String, String)> {
    let fields = [&[("name", "Location"), ("address", address), ("kind", "text")], others].concat();
    let fields = fields
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value.to_owned()));

    fields.chain(known(types)).collect()
}

async fn assert_toast(app: &Application, user: &User, response: TestResponse, page: &str, message: &str) {
    response.assert_redirect_to(page);
    app.get(page)
        .acting_as(user)
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .flash("toast", message);
}

#[laravel::test]
async fn only_managers_and_visitors_open_the_pages(app: Application) -> laravel::Result<()> {
    let superadmin = install(Locale::En).await?;
    let (family, sam, books, _) = space_with_types("family", Locale::En).await?;
    let location = create_shared(&sam, &family, "location").await?;
    let pages: Vec<_> = routes(&app)
        .await?
        .into_iter()
        .filter(|(_, uri)| uri.starts_with("/{tenant}/shared-fields") || uri.starts_with("/{tenant}/champs-partages"))
        .map(|(method, uri)| {
            let path = uri
                .replace("{tenant}", "family")
                .replace("{field}", &location.to_string());
            (method, path)
        })
        .collect();
    assert_eq!(pages.len(), 12, "{pages:?}");

    for role in [Role::Member, Role::Reader] {
        let user = User::factory().create().await?;
        memberships::add(&user, &family, role).await?;
        for (method, path) in &pages {
            let response = app.request(method.clone(), path).acting_as(&user).await;
            if *method == Method::GET && path.contains("champs-partages") {
                response.assert_redirect();
            } else {
                response.assert_forbidden();
            }
        }
        app.get("/family")
            .acting_as(&user)
            .await
            .assert_inertia()
            .equals("currentSpace.links.sharedFields", Value::Null);
    }
    app.get("/family/shared-fields")
        .acting_as(&superadmin)
        .await
        .assert_not_found();

    app.post(format!("/admin/spaces/{}/visit", family.id))
        .acting_as(&superadmin)
        .await
        .assert_redirect_to("/family");
    let page = format!("/family/shared-fields/{location}");
    for path in [
        "/family/shared-fields",
        "/family/shared-fields/create",
        &page,
        &missing("family", &books),
    ] {
        app.get(path).acting_as(&superadmin).await.assert_ok();
    }
    app.post(missing("family", &books))
        .acting_as(&superadmin)
        .form([("field", location.to_string())])
        .await
        .assert_redirect_to(list("family", &books));
    app.put(&page)
        .acting_as(&superadmin)
        .form(form("place", &[], &[&books]))
        .await
        .assert_redirect_to("/family/shared-fields");
    assert_eq!(addresses(&family, &books).await?, ["name", "place"]);
    app.delete(&page)
        .acting_as(&superadmin)
        .form(known(&[&books]))
        .await
        .assert_redirect_to("/family/shared-fields");
    app.post("/family/shared-fields")
        .acting_as(&superadmin)
        .form(form("shelf", &[], &[]))
        .await
        .assert_redirect_to("/family/shared-fields");
    let name = places(&family, &books).await?.pop().unwrap().field_id;
    app.post(format!("{}/{name}/sharing", list("family", &books)))
        .acting_as(&superadmin)
        .await
        .assert_redirect_to(list("family", &books));
    assert_eq!(shared(&family).await?.len(), 2);

    Ok(())
}

#[laravel::test]
async fn sharing_a_field_keeps_its_place(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let (family, sam, books, records) = space_with_types("family", Locale::En).await?;
    let location = add_own(&sam, &family, &books, "location").await?;
    add_own(&sam, &family, &books, "isbn").await?;
    let page = list("family", &books);
    app.get(&page)
        .acting_as(&sam)
        .await
        .assert_inertia()
        .equals("links.addShared", missing("family", &books))
        .equals("fields.1.shared", Value::Null);
    app.get(format!("{page}/{location}"))
        .acting_as(&sam)
        .await
        .assert_inertia()
        .equals("sharing", format!("{page}/{location}/sharing"));

    let before = places(&family, &books).await?;
    let shared = app.post(format!("{page}/{location}/sharing")).acting_as(&sam).await;
    assert_toast(&app, &sam, shared, &page, "The field is now shared.").await;

    let after = places(&family, &books).await?;
    let ids = |places: &[FieldPlace]| {
        places
            .iter()
            .map(|place| (place.id, place.field_id))
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&before), ids(&after));
    let entries = journal(&family).await?.len();
    // Another manager had the page open...
    app.post(format!("{page}/{location}/sharing"))
        .acting_as(&sam)
        .await
        .assert_redirect_to(&page);
    assert_eq!(journal(&family).await?.len(), entries);

    for (types, badge) in [(1, "Shared: 1 item type"), (2, "Shared: 2 item types")] {
        app.get(&page)
            .acting_as(&sam)
            .await
            .assert_inertia()
            .equals("fields.1.shared", badge);
        if types == 1 {
            add_shared(&sam, &family, &records, location).await?;
        }
    }

    Ok(())
}

#[laravel::test]
async fn a_change_shows_in_every_type(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let (family, sam, books, records) = space_with_types("family", Locale::En).await?;
    add_own(&sam, &family, &books, "isbn").await?;
    let location = create_shared(&sam, &family, "location").await?;
    for (item_type, required) in [(&books, vec![("required", "1")]), (&records, vec![])] {
        let id = location.to_string();
        app.post(missing("family", item_type))
            .acting_as(&sam)
            .form([vec![("field", id.as_str())], required].concat())
            .await
            .assert_redirect_to(list("family", item_type));
    }
    fields::reorder(&family, records.id, &[location]).await?;
    let state = async || -> laravel::Result<Vec<State>> {
        let mut state = Vec::new();
        for item_type in [&books, &records] {
            let places = places(&family, item_type).await?;
            let index = places.iter().position(|place| place.field_id == location).unwrap();
            let (place, field) = (&places[index], &places[index].field);
            state.push((index, place.required, field.address.clone(), field.settings.max_length));
        }

        Ok(state)
    };
    assert_eq!(
        state().await?,
        [
            (2, true, "location".to_owned(), None),
            (0, false, "location".to_owned(), None)
        ]
    );

    // From the shared fields, which don't touch "Required"...
    app.put(format!("/family/shared-fields/{location}"))
        .acting_as(&sam)
        .form(form(
            "place",
            &[("max_length", "50"), ("required", "1")],
            &[&books, &records],
        ))
        .await
        .assert_redirect_to("/family/shared-fields");
    assert_eq!(
        state().await?,
        [
            (2, true, "place".to_owned(), Some(50)),
            (0, false, "place".to_owned(), Some(50))
        ]
    );

    // From one of the types, whose form names them all...
    let page = format!("{}/{location}", list("family", &books));
    app.get(&page)
        .acting_as(&sam)
        .await
        .assert_inertia()
        .component("Spaces/Fields/Edit")
        .equals("sharedBy", named(&[&books, &records]))
        .equals("sharing", Value::Null)
        .equals("field.required", true);
    app.put(&page)
        .acting_as(&sam)
        .form(form("shelf", &[], &[&books, &records]))
        .await
        .assert_redirect_to(list("family", &books));
    assert_eq!(
        state().await?,
        [
            (2, false, "shelf".to_owned(), None),
            (0, false, "shelf".to_owned(), None)
        ]
    );

    app.get(format!("/family/shared-fields/{location}"))
        .acting_as(&sam)
        .await
        .assert_inertia()
        .component("Spaces/SharedFields/Edit")
        .equals("sharedBy", named(&[&books, &records]));
    let name = places(&family, &books).await?.remove(0).field_id;
    app.get(format!("{}/{name}", list("family", &books)))
        .acting_as(&sam)
        .await
        .assert_inertia()
        .equals("sharedBy", Value::Null);

    Ok(())
}

#[laravel::test]
async fn an_address_taken_in_one_of_the_types_is_refused(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let (family, sam, books, records) = space_with_types("family", Locale::En).await?;
    let location = create_shared(&sam, &family, "location").await?;
    add_shared(&sam, &family, &books, location).await?;
    let own = add_own(&sam, &family, &records, "location").await?;
    let id = location.to_string();
    let add = async || {
        app.post(missing("family", &records))
            .acting_as(&sam)
            .form([("field", id.as_str())])
            .await
    };

    add().await.assert_invalid_messages(&[(
        "field",
        "The field “location” of “Records” has the same address. Change one of the two first.",
    )]);
    assert_eq!(addresses(&family, &records).await?, ["name", "location"]);

    fields::change(&sam, &family, records.id, own, choices("shelf"), false, &[])
        .await?
        .unwrap();
    add().await.assert_redirect_to(list("family", &records));

    // The type in the way isn't always the one of the page...
    let taken = [(
        "address",
        "The field “shelf” of “Records” has this address. Choose another one.",
    )];
    for page in [
        format!("/family/shared-fields/{location}"),
        format!("{}/{location}", list("family", &books)),
    ] {
        app.put(page)
            .acting_as(&sam)
            .form(form("shelf", &[], &[&books, &records]))
            .await
            .assert_invalid_messages(&taken);
    }

    // A field that belongs to a type can't take the address of a shared one there...
    let taken = [(
        "address",
        "The field “location” of “Records” has this address. Choose another one.",
    )];
    app.post(list("family", &records))
        .acting_as(&sam)
        .form(form("location", &[], &[]))
        .await
        .assert_invalid_messages(&taken);
    app.put(format!("{}/{own}", list("family", &records)))
        .acting_as(&sam)
        .form(form("location", &[], &[]))
        .await
        .assert_invalid_messages(&taken);
    assert_eq!(addresses(&family, &records).await?, ["name", "shelf", "location"]);

    // Two shared fields can have the same address, but not in the same type...
    let other = create_shared(&sam, &family, "location").await?;
    let refused = shared_fields::add(&sam, &family, books.id, other, false).await?;
    assert!(matches!(refused, Err(Refused::Taken { .. })), "{refused:?}");

    Ok(())
}

#[laravel::test]
async fn a_type_lists_only_the_shared_fields_that_it_misses(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let (family, sam, books, records) = space_with_types("family", Locale::En).await?;
    let page = missing("family", &books);
    app.get(&page)
        .acting_as(&sam)
        .await
        .assert_inertia()
        .component("Spaces/Fields/AddShared")
        .equals("sharedFields", "/family/shared-fields")
        .has_count("fields", 0);
    let location = create_shared(&sam, &family, "location").await?;
    let shelf = create_shared(&sam, &family, "shelf").await?;
    let own = add_own(&sam, &family, &records, "isbn").await?;
    add_shared(&sam, &family, &books, shelf).await?;

    app.get(&page)
        .acting_as(&sam)
        .await
        .assert_inertia()
        .has_count("fields", 1)
        .equals("fields.0.id", location.to_string())
        .equals("fields.0.canBeRequired", true);

    let add = async |id: String| app.post(&page).acting_as(&sam).form([("field", id)]).await;
    for nothing in ["", "location"] {
        add(nothing.to_owned())
            .await
            .assert_invalid_messages(&[("field", "Choose a field.")]);
    }
    // The page was open while someone added or deleted it...
    let fields = list("family", &books);
    let twice = add(shelf.to_string()).await;
    assert_toast(&app, &sam, twice, &fields, "This item type already has this field.").await;
    for gone in [str::ulid(), own] {
        let gone = add(gone.to_string()).await;
        assert_toast(&app, &sam, gone, &fields, "This field no longer exists.").await;
    }
    assert_eq!(addresses(&family, &books).await?, ["name", "shelf"]);

    item_types::delete(&sam, &family, books.id).await?.unwrap();
    app.get(&page)
        .acting_as(&sam)
        .await
        .assert_redirect_to("/family/item-types");
    add(location.to_string()).await.assert_redirect_to("/family/item-types");
    assert_eq!(shared(&family).await?, [location, shelf]);

    Ok(())
}

#[laravel::test]
async fn a_yes_no_is_never_required(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let (family, sam, books, _) = space_with_types("family", Locale::En).await?;
    shared_fields::create(&sam, &family, FieldKind::YesNo, choices("signed")).await?;
    let signed = shared(&family).await?[0];
    app.get(missing("family", &books))
        .acting_as(&sam)
        .await
        .assert_inertia()
        .equals("fields.0.canBeRequired", false);

    shared_fields::add(&sam, &family, books.id, signed, true)
        .await?
        .unwrap();

    assert!(!places(&family, &books).await?[1].required);

    Ok(())
}

#[laravel::test]
async fn a_field_removed_from_its_last_type_is_still_offered(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let (family, sam, books, records) = space_with_types("family", Locale::En).await?;
    let location = add_own(&sam, &family, &books, "location").await?;
    shared_fields::share(&sam, &family, books.id, location).await?.unwrap();
    add_shared(&sam, &family, &records, location).await?;

    for (item_type, left) in [(&books, named(&[&records])), (&records, named(&[]))] {
        let page = list("family", item_type);
        let removed = app.delete(format!("{page}/{location}")).acting_as(&sam).await;
        assert_toast(&app, &sam, removed, &page, "The field was removed from this item type.").await;
        app.get("/family/shared-fields")
            .acting_as(&sam)
            .await
            .assert_inertia()
            .component("Spaces/SharedFields/Index")
            .equals("fields.0.types", left);
    }

    // Another manager still has it on their screen...
    let page = list("family", &books);
    for method in [Method::GET, Method::PUT, Method::DELETE] {
        let gone = app
            .request(method, format!("{page}/{location}"))
            .acting_as(&sam)
            .form(form("location", &[], &[]))
            .await;
        let message = "This item type no longer has this field. It may still be in the shared fields.";
        assert_toast(&app, &sam, gone, &page, message).await;
    }
    // No type uses it, so any address is free...
    shared_fields::change(&sam, &family, location, choices("name"), &[])
        .await?
        .unwrap();
    shared_fields::change(&sam, &family, location, choices("location"), &[])
        .await?
        .unwrap();

    for item_type in [&books, &records] {
        app.get(missing("family", item_type))
            .acting_as(&sam)
            .await
            .assert_inertia()
            .equals("fields.0.id", location.to_string());
        add_shared(&sam, &family, item_type, location).await?;
    }
    let deleted = app
        .delete(format!("/family/shared-fields/{location}"))
        .acting_as(&sam)
        .form(known(&[&books, &records]))
        .await;
    assert_toast(&app, &sam, deleted, "/family/shared-fields", "The field was deleted.").await;
    for item_type in [&books, &records] {
        assert_eq!(addresses(&family, item_type).await?, ["name"]);
    }
    for method in [Method::GET, Method::PUT, Method::DELETE] {
        let gone = app
            .request(method, format!("/family/shared-fields/{location}"))
            .acting_as(&sam)
            .form(form("location", &[], &[]))
            .await;
        assert_toast(
            &app,
            &sam,
            gone,
            "/family/shared-fields",
            "This field no longer exists.",
        )
        .await;
    }

    Ok(())
}

#[laravel::test]
async fn the_only_field_of_a_type_stays(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let (family, sam, books, records) = space_with_types("family", Locale::En).await?;
    let location = create_shared(&sam, &family, "location").await?;
    let kept = create_type(&sam, &family, "Games").await?;
    for item_type in [&books, &records, &kept] {
        let name = places(&family, item_type).await?[0].field_id;
        add_shared(&sam, &family, item_type, location).await?;
        if item_type.id != kept.id {
            fields::remove(&sam, &family, item_type.id, name).await?.unwrap();
        }
    }

    let page = list("family", &books);
    let removed = app.delete(format!("{page}/{location}")).acting_as(&sam).await;
    let message = "This field stays: it is the only one of Books. An item type keeps at least one.";
    assert_toast(&app, &sam, removed, &page, message).await;
    let deleted = app
        .delete(format!("/family/shared-fields/{location}"))
        .acting_as(&sam)
        .form(known(&[&books, &records, &kept]))
        .await;
    let message = "This field stays: it is the only one of Books, Records. An item type keeps at least one.";
    assert_toast(&app, &sam, deleted, "/family/shared-fields", message).await;
    assert_eq!(addresses(&family, &books).await?, ["location"]);
    // It isn't the only one there...
    fields::remove(&sam, &family, kept.id, location).await?.unwrap();

    Ok(())
}

#[laravel::test]
async fn a_change_never_reaches_a_type_that_the_page_did_not_name(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let (family, sam, books, records) = space_with_types("family", Locale::En).await?;
    let location = add_own(&sam, &family, &books, "location").await?;
    // The pages were open before the field was shared, and added to another type...
    shared_fields::share(&sam, &family, books.id, location).await?.unwrap();
    add_shared(&sam, &family, &records, location).await?;

    let own = format!("{}/{location}", list("family", &books));
    let shared_page = format!("/family/shared-fields/{location}");
    let message = [("types", "Someone just added this field to Records. Nothing was changed")];
    for (method, page) in [
        (Method::PUT, &own),
        (Method::PUT, &shared_page),
        (Method::DELETE, &shared_page),
    ] {
        app.request(method, page)
            .acting_as(&sam)
            .form(form("place", &[], &[&books]))
            .await
            .assert_invalid_messages(&message);
    }
    for item_type in [&books, &records] {
        assert_eq!(addresses(&family, item_type).await?, ["name", "location"]);
    }

    // Now that the page names them all, or even one that no longer uses it...
    fields::remove(&sam, &family, records.id, location).await?.unwrap();
    app.put(&own)
        .acting_as(&sam)
        .form(form("place", &[], &[&books, &records]))
        .await
        .assert_redirect_to(list("family", &books));

    Ok(())
}

#[laravel::test]
async fn deleting_a_type_keeps_its_shared_fields(_app: Application) -> laravel::Result<()> {
    let (family, sam, books, records) = space_with_types("family", Locale::En).await?;
    let location = add_own(&sam, &family, &books, "location").await?;
    shared_fields::share(&sam, &family, books.id, location).await?.unwrap();
    add_shared(&sam, &family, &records, location).await?;

    item_types::delete(&sam, &family, books.id).await?.unwrap();

    assert_eq!(addresses(&family, &records).await?, ["name", "location"]);
    item_types::delete(&sam, &family, records.id).await?.unwrap();
    assert_eq!(shared(&family).await?, [location]);

    Ok(())
}

/// Two managers at once, on committed data: each pair runs several times, since a race doesn't show every time.
#[laravel::test]
async fn simultaneous_changes_keep_the_addresses_unique() -> laravel::Result<()> {
    let app = create_committing("test_shared_fields_addresses");

    app.scope(async || {
        rebuild_database(&app).await;
        let (family, sam, books, records) = space_with_types("family", Locale::En).await?;
        let kim = User::factory().create().await?;
        let in_books = [books.id];

        for round in 0..5 {
            let wanted = format!("wanted-{round}");
            let assert_one_won = |first: &Result<(), Refused>, second: &Result<(), Refused>| {
                assert!(
                    matches!(
                        (first, second),
                        (Ok(()), Err(Refused::Taken { .. })) | (Err(Refused::Taken { .. }), Ok(()))
                    ),
                    "{first:?}, {second:?}"
                );
            };

            // A shared field and one of the type...
            let id = create_shared(&sam, &family, &wanted).await?;
            let (first, second) = task::try_join!(
                shared_fields::add(&sam, &family, books.id, id, false),
                fields::add(&kim, &family, books.id, FieldKind::Year, choices(&wanted), false),
            )?;
            assert_one_won(&first, &second);

            // The address of a shared field, from the other type that uses it...
            let moving = create_shared(&sam, &family, &format!("moving-{round}")).await?;
            add_shared(&sam, &family, &books, moving).await?;
            add_shared(&sam, &family, &records, moving).await?;
            let taken = format!("taken-{round}");
            let (first, second) = task::try_join!(
                fields::change(&sam, &family, records.id, moving, choices(&taken), false, &in_books),
                fields::add(&kim, &family, books.id, FieldKind::Year, choices(&taken), false),
            )?;
            assert_one_won(&first, &second);

            // Two shared fields with the same address...
            let address = format!("twin-{round}");
            let twins = [
                create_shared(&sam, &family, &address).await?,
                create_shared(&sam, &family, &address).await?,
            ];
            let (first, second) = task::try_join!(
                shared_fields::add(&sam, &family, books.id, twins[0], false),
                shared_fields::add(&kim, &family, books.id, twins[1], false),
            )?;
            assert_one_won(&first, &second);

            // The same field, twice...
            let same = create_shared(&sam, &family, &format!("same-{round}")).await?;
            let (first, second) = task::try_join!(
                shared_fields::add(&sam, &family, books.id, same, false),
                shared_fields::add(&kim, &family, books.id, same, false),
            )?;
            assert!(
                matches!(
                    (&first, &second),
                    (Ok(()), Err(Refused::Already)) | (Err(Refused::Already), Ok(()))
                ),
                "{first:?}, {second:?}"
            );
        }

        for item_type in [&books, &records] {
            let mut addresses = addresses(&family, item_type).await?;
            let count = addresses.len();
            addresses.sort();
            addresses.dedup();
            assert_eq!(addresses.len(), count);
        }

        Ok(())
    })
    .await
}

#[laravel::test]
async fn simultaneous_removals_leave_a_field() -> laravel::Result<()> {
    let app = create_committing("test_shared_fields_removal");

    app.scope(async || {
        rebuild_database(&app).await;
        let (family, sam, books, records) = space_with_types("family", Locale::En).await?;
        let kim = User::factory().create().await?;
        let (in_books, in_both) = ([books.id], [books.id, records.id]);

        for round in 0..5 {
            // Its deletion everywhere, while the other field of a type goes...
            let location = create_shared(&sam, &family, "location").await?;
            add_shared(&sam, &family, &books, location).await?;
            add_shared(&sam, &family, &records, location).await?;
            let own = places(&family, &books).await?[0].field_id;
            let (deleted, removed) = task::try_join!(
                shared_fields::delete(&sam, &family, location, &in_both),
                fields::remove(&kim, &family, books.id, own),
            )?;
            match (&deleted, &removed) {
                (Ok(()), Err(Refused::Last(_))) => {}
                (Err(Refused::Last(types)), Ok(_)) => {
                    assert_eq!(types, &["Books"]);
                    add_own(&sam, &family, &books, &format!("deleted-{round}")).await?;
                    shared_fields::delete(&sam, &family, location, &[books.id, records.id])
                        .await?
                        .unwrap();
                }
                _ => panic!("{deleted:?}, {removed:?}"),
            }
            assert_eq!(places(&family, &books).await?.len(), 1);

            // Two shared fields, which are the only ones of a type...
            let own = places(&family, &books).await?[0].field_id;
            shared_fields::share(&sam, &family, books.id, own).await?.unwrap();
            let other = create_shared(&sam, &family, &format!("other-{round}")).await?;
            add_shared(&sam, &family, &books, other).await?;
            let (removed, deleted) = task::try_join!(
                fields::remove(&sam, &family, books.id, own),
                shared_fields::delete(&kim, &family, other, &in_books),
            )?;
            assert!(
                matches!(
                    (&removed, &deleted),
                    (Ok(_), Err(Refused::Last(_))) | (Err(Refused::Last(_)), Ok(()))
                ),
                "{removed:?}, {deleted:?}"
            );
            assert_eq!(places(&family, &books).await?.len(), 1);
        }

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_space_never_sees_the_shared_fields_of_another() -> laravel::Result<()> {
    let app = create_committing("test_shared_fields_isolation");

    app.scope(async || {
        rebuild_database(&app).await;
        install(Locale::En).await?;
        let (family, sam, books, _) = space_with_types("family", Locale::En).await?;
        let location = create_shared(&sam, &family, "location").await?;
        let club = create!(Space::factory() { address: "club", language: Locale::En }).await?;
        memberships::add(&sam, &club, Role::Manager).await?;
        let games = create_type(&sam, &club, "Games").await?;

        for page in ["/club/shared-fields", &missing("club", &games)] {
            app.get(page)
                .acting_as(&sam)
                .await
                .assert_inertia()
                .has_count("fields", 0);
        }
        for method in [Method::GET, Method::PUT, Method::DELETE] {
            app.request(method, format!("/club/shared-fields/{location}"))
                .acting_as(&sam)
                .form(form("stolen", &[], &[]))
                .await
                .assert_redirect_to("/club/shared-fields");
        }
        app.post(missing("club", &games))
            .acting_as(&sam)
            .form([("field", location.to_string())])
            .await
            .assert_redirect_to(list("club", &games));
        let name = places(&family, &books).await?[0].field_id;
        app.post(format!("{}/{name}/sharing", list("club", &games)))
            .acting_as(&sam)
            .await
            .assert_redirect_to(list("club", &games));

        assert_eq!(addresses(&club, &games).await?, ["name"]);
        assert_eq!(shared(&family).await?, [location]);
        let field = shared_fields::find(&family, location).await?.unwrap();
        assert_eq!(field.address, "location");

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_journal_tells_what_happened_to_a_shared_field(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let (family, sam, books, records) = space_with_types("family", Locale::En).await?;
    let location = add_own(&sam, &family, &books, "location").await?;
    let before = journal(&family).await?.len();
    shared_fields::share(&sam, &family, books.id, location).await?.unwrap();
    add_shared(&sam, &family, &records, location).await?;
    // Saved without a change, it writes nothing...
    shared_fields::change(&sam, &family, location, choices("location"), &[books.id, records.id])
        .await?
        .unwrap();
    let place = Choices {
        name: "location".to_owned(),
        ..choices("place")
    };
    fields::change(&sam, &family, records.id, location, place, true, &[books.id])
        .await?
        .unwrap();
    fields::remove(&sam, &family, books.id, location).await?.unwrap();
    shared_fields::delete(&sam, &family, location, &[books.id, records.id])
        .await?
        .unwrap();
    shared_fields::create(&sam, &family, FieldKind::Text, choices("shelf")).await?;

    let detail = |label: &str, value: &str| json!({ "label": label, "value": value });
    let name = detail("Name", "location");
    let place = detail("Address", "place");
    let expected = [
        (
            "Shared field created",
            json!([
                detail("Name", "shelf"),
                detail("Address", "shelf"),
                detail("Kind", "Text")
            ]),
        ),
        (
            "Shared field deleted",
            json!([name, detail("Item types", "Records"), place]),
        ),
        (
            "Shared field removed from an item type",
            json!([name, detail("Item type", "Books"), place]),
        ),
        // "Required" only changes in the type...
        (
            "Field changed",
            json!([name, detail("Item type", "Records"), detail("Required", "No → Yes")]),
        ),
        (
            "Shared field changed",
            json!([
                name,
                detail("Item types", "Books, Records"),
                detail("Address", "location → place")
            ]),
        ),
        (
            "Shared field added to an item type",
            json!([
                name,
                detail("Item type", "Records"),
                detail("Address", "location"),
                detail("Required", "No")
            ]),
        ),
        (
            "Field shared",
            json!([name, detail("Item type", "Books"), detail("Address", "location")]),
        ),
    ];
    assert_eq!(journal(&family).await?.len(), before + expected.len());
    let page = app.get("/family/journal").acting_as(&sam).await;
    let page = page.assert_inertia();
    for (index, (what, details)) in expected.into_iter().enumerate() {
        page.equals(&format!("entries.{index}.what"), what)
            .equals(&format!("entries.{index}.details"), details);
    }

    Ok(())
}

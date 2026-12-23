use app::actions::activity_log::{self, Entry};
use app::actions::security_log::{self, Method, Reason};
use app::models::{
    Author, EntityType, EntityTypeProperty, ItemType, ItemTypeProperty, LogName, PropertyKind, Setting, User,
};
use app::testing::{google_accepts, last_login_code, login_form, with_google};
use laravel::auth::social::{self, Provider};
use laravel::db;
use laravel::mail;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::json;
use spatie_activitylog::Activity;

/// The entries, but those of the `users` log: creating the test's users adds some, which their own tests check.
async fn entries_but_users() -> laravel::Result<Vec<Activity>> {
    Activity::query()
        .filter(Activity::log_name.ne(LogName::Users.as_str()))
        .order_by(Activity::id)
        .get()
        .await
}

/// The newest of [`entries_but_users`].
async fn last_entry_but_users() -> laravel::Result<Activity> {
    Ok(entries_but_users().await?.pop().expect("an activity"))
}

async fn books() -> laravel::Result<ItemType> {
    let item_type = create!(ItemType::factory() { singular: "Livre", plural: "Livres", slug: "livres" }).await?;
    create!(item_type.properties() {
        label: "Auteur",
        slug: "auteur",
        kind: PropertyKind::Text,
        required: true,
        position: 0,
    })
    .await?;

    Ok(item_type)
}

async fn authors() -> laravel::Result<EntityType> {
    let entity_type = create!(EntityType::factory() { singular: "Auteur", plural: "Auteurs", slug: "auteurs" }).await?;
    create!(entity_type.properties() {
        label: "Nom",
        slug: "nom",
        kind: PropertyKind::Text,
        required: true,
        position: 0,
    })
    .await?;

    Ok(entity_type)
}

#[laravel::test]
async fn administrators_read_the_log_newest_first(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    Entry::new(LogName::Security, "signed_in").by(&admin).record().await?;
    Entry::new(LogName::Settings, "updated").by(&admin).record().await?;

    app.get("/activity-log")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("ActivityLog/Index")
        .has_count("entries.data", 3)
        .equals("entries.data.0.log", "settings")
        .equals("entries.data.0.causer_type", "user")
        .equals("entries.data.0.causer_id", admin.id.to_string())
        .equals("entries.data.1.event", "signed_in")
        .equals("entries.data.2.log", "users")
        .equals("users.0.id", admin.id.to_string())
        .equals("users.0.name", admin.name.as_str());

    Ok(())
}

#[laravel::test]
async fn the_log_filters_by_log_and_by_user(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let ada = User::factory().create().await?;
    Entry::new(LogName::Security, "signed_in").by(&admin).record().await?;
    Entry::new(LogName::Security, "signed_in").by(&ada).record().await?;
    Entry::new(LogName::Settings, "updated").by(&ada).record().await?;
    Entry::new(LogName::Security, "sign_in_refused").record().await?;

    app.get(format!("/activity-log?log=security&author={}", ada.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("entries.data", 1)
        .equals("entries.data.0.log", "security")
        .equals("entries.data.0.causer_id", ada.id.to_string())
        .equals("filters.log", "security");

    app.get("/activity-log?log=nonsense")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("entries.data", 6);

    Ok(())
}

#[laravel::test]
async fn the_log_is_paginated_and_its_links_keep_the_filters(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    for _ in 0..51 {
        Entry::new(LogName::Security, "signed_in").by(&admin).record().await?;
    }

    app.get("/activity-log?log=security&page=2")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("entries.data", 1)
        .equals("entries.current_page", 2)
        .satisfies("entries.first_page_url", |url: String| url.contains("log=security"));

    Ok(())
}

#[laravel::test]
async fn other_users_cannot_read_the_log(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/activity-log").acting_as(&user).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn item_type_changes_are_logged_as_the_administrator_who_made_them(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/item-types")
        .acting_as(&admin)
        .json(json!({
            "singular": "Livre",
            "plural": "Livres",
            "gender": "masculine",
            "slug": "livres",
            "properties": [{ "label": "Auteur", "slug": "auteur", "kind": "text", "required": true }],
            "header": { "subtitle_position": "below", "templates": [{ "title": [{ "property": "auteur" }] }] },
        }))
        .await
        .assert_redirect_to("/item-types");
    let item_type = ItemType::first_where(ItemType::slug.eq("livres"))
        .await?
        .expect("the type");
    let author_id = item_type.properties().first_or_fail().await?.id;

    app.put(format!("/item-types/{}", item_type.id))
        .acting_as(&admin)
        .json(json!({ "singular": "Roman", "plural": "Romans", "gender": "masculine", "slug": "livres" }))
        .await
        .assert_redirect_to("/item-types");
    app.delete(format!("/item-types/{}", item_type.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/item-types");

    let logged: Vec<_> = entries_but_users()
        .await?
        .into_iter()
        .map(|activity| {
            (
                activity.subject_type.unwrap_or_default(),
                activity.event.unwrap_or_default(),
                activity.properties["name"].clone(),
            )
        })
        .collect();
    assert_eq!(
        logged,
        [
            ("item_type".to_owned(), "created".to_owned(), json!("Livres")),
            ("item_type_property".to_owned(), "created".to_owned(), json!("Auteur")),
            ("item_type".to_owned(), "updated".to_owned(), json!("Romans")),
            ("item_type_property".to_owned(), "deleted".to_owned(), json!("Auteur")),
            ("item_type".to_owned(), "deleted".to_owned(), json!("Romans")),
        ]
    );

    let creation = &entries_but_users().await?[0];
    assert_eq!(
        creation.attribute_changes["attributes"]["header"],
        json!({ "subtitle_position": "below", "templates": [{
            "title": [{ "property": author_id, "prefix": "", "suffix": "", "secondary": false, "fields": [] }],
            "subtitle": [],
        }] })
    );

    let update = &entries_but_users().await?[2];
    assert_eq!(update.log_name.as_deref(), Some("item_types"));
    assert_eq!(update.causer_id.as_deref(), Some(admin.id.to_string().as_str()));
    assert_eq!(
        update.attribute_changes,
        json!({
            "old": { "singular": "Livre", "plural": "Livres" },
            "attributes": { "singular": "Roman", "plural": "Romans" },
        })
    );

    Ok(())
}

#[laravel::test]
async fn each_removed_property_is_logged(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let item_type = books().await?;

    app.put(format!("/item-types/{}/properties", item_type.id))
        .acting_as(&admin)
        .json(json!({ "properties": [{ "label": "Pages", "slug": "pages", "kind": "number", "required": false }] }))
        .await
        .assert_redirect_to("/item-types");

    let logged: Vec<_> = entries_but_users()
        .await?
        .into_iter()
        .skip(2)
        .map(|activity| (activity.event.unwrap_or_default(), activity.properties["name"].clone()))
        .collect();
    assert_eq!(
        logged,
        [
            ("deleted".to_owned(), json!("Auteur")),
            ("created".to_owned(), json!("Pages"))
        ]
    );
    assert_eq!(
        entries_but_users().await?[2].properties["item_type_id"],
        json!(item_type.id.to_string())
    );

    Ok(())
}

#[laravel::test]
async fn header_changes_are_logged_on_their_type(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let item_type = books().await?;
    let pages = create!(item_type.properties() {
        label: "Pages",
        slug: "pages",
        kind: PropertyKind::Number,
        required: false,
        position: 1,
    })
    .await?;
    let author = item_type
        .properties()
        .filter(ItemTypeProperty::slug.eq("auteur"))
        .first_or_fail()
        .await?;
    let entry = |id| json!({ "property": id, "prefix": "", "suffix": "", "secondary": false, "fields": [] });

    app.put(format!("/item-types/{}/header", item_type.id))
        .acting_as(&admin)
        .json(json!({ "header": { "subtitle_position": "below", "templates": [
            { "title": [{ "property": "auteur" }], "subtitle": [{ "property": "pages" }] },
        ] } }))
        .await
        .assert_redirect_to("/item-types");

    let activity = last_entry_but_users().await?;
    assert_eq!(activity.subject_type.as_deref(), Some("item_type"));
    assert_eq!(activity.event.as_deref(), Some("updated"));
    assert_eq!(activity.causer_id.as_deref(), Some(admin.id.to_string().as_str()));
    assert_eq!(activity.properties["name"], json!("Livres"));
    assert_eq!(activity.attribute_changes["old"]["header"]["templates"], json!([]));
    assert_eq!(
        activity.attribute_changes["attributes"]["header"]["templates"],
        json!([{ "title": [entry(author.id)], "subtitle": [entry(pages.id)] }])
    );

    let before = entries_but_users().await?.len();
    app.put(format!("/item-types/{}/header", item_type.id))
        .acting_as(&admin)
        .json(json!({ "header": { "subtitle_position": "below", "templates": [
            { "title": [{ "property": "auteur" }], "subtitle": [{ "property": "pages" }] },
        ] } }))
        .await
        .assert_redirect_to("/item-types");
    assert_eq!(entries_but_users().await?.len(), before, "the same header logs nothing");

    app.put(format!("/item-types/{}/properties", item_type.id))
        .acting_as(&admin)
        .json(json!({ "properties": [
            { "id": author.id, "label": "Auteur", "slug": "auteur", "kind": "text", "required": true },
        ] }))
        .await
        .assert_redirect_to("/item-types");

    let activity = last_entry_but_users().await?;
    assert_eq!(activity.subject_type.as_deref(), Some("item_type"));
    assert_eq!(
        activity.attribute_changes["attributes"]["header"]["templates"],
        json!([{ "title": [entry(author.id)], "subtitle": [] }])
    );

    Ok(())
}

#[laravel::test]
async fn a_header_stored_without_displays_nor_fields_changes_only_with_one(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let item_type = books().await?;
    let author = item_type.properties().first_or_fail().await?;
    let stored = json!({ "subtitle_position": "below", "templates": [
        { "title": [{ "property": author.id, "prefix": "", "suffix": "" }], "subtitle": [] },
    ] })
    .to_string();
    let id = item_type.id;
    db::query!("UPDATE item_types SET header = {stored}::jsonb WHERE id = {id}")
        .update()
        .await?;
    let before = entries_but_users().await?.len();
    let save = |secondary: bool| {
        app.put(format!("/item-types/{id}/header")).acting_as(&admin).json(
            json!({ "header": { "subtitle_position": "below", "templates": [
                { "title": [{ "property": "auteur", "secondary": secondary }] },
            ] } }),
        )
    };

    app.get("/item-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("itemTypes.0.header.templates.0.title.0.secondary", false)
        .equals("itemTypes.0.header.templates.0.title.0.fields", json!([]));
    save(false).await.assert_redirect_to("/item-types");
    assert_eq!(entries_but_users().await?.len(), before, "the same header logs nothing");

    save(true).await.assert_redirect_to("/item-types");
    let changes = last_entry_but_users().await?.attribute_changes;
    let display = |side: &str| changes[side]["header"]["templates"][0]["title"][0]["secondary"].clone();
    assert_eq!((display("old"), display("attributes")), (json!(false), json!(true)));

    Ok(())
}

#[laravel::test]
async fn layout_changes_are_logged_on_their_type(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let item_type = books().await?;
    let pages = create!(item_type.properties() {
        label: "Pages",
        slug: "pages",
        kind: PropertyKind::Number,
        required: false,
        position: 1,
    })
    .await?;
    let author = item_type
        .properties()
        .filter(ItemTypeProperty::slug.eq("auteur"))
        .first_or_fail()
        .await?;
    let path = format!("/item-types/{}/layout", item_type.id);
    let layout = json!({ "layout": { "left": ["pages"], "right": [], "wide": ["auteur"] } });

    app.put(&path)
        .acting_as(&admin)
        .json(layout.clone())
        .await
        .assert_redirect_to("/item-types");

    let activity = last_entry_but_users().await?;
    assert_eq!(activity.subject_type.as_deref(), Some("item_type"));
    assert_eq!(activity.event.as_deref(), Some("updated"));
    assert_eq!(activity.causer_id.as_deref(), Some(admin.id.to_string().as_str()));
    assert_eq!(activity.properties["name"], json!("Livres"));
    assert_eq!(activity.attribute_changes["old"]["layout"], json!(null));
    assert_eq!(
        activity.attribute_changes["attributes"]["layout"],
        json!({ "left": [pages.id], "right": [], "wide": [author.id], "fields": {} })
    );

    let before = entries_but_users().await?.len();
    app.put(&path)
        .acting_as(&admin)
        .json(layout)
        .await
        .assert_redirect_to("/item-types");
    assert_eq!(entries_but_users().await?.len(), before, "the same layout logs nothing");

    // Deleting a property that both the header and the layout use changes both in one entry.
    let entry = |id| json!({ "property": id, "prefix": "", "suffix": "", "secondary": false, "fields": [] });
    app.put(format!("/item-types/{}/header", item_type.id))
        .acting_as(&admin)
        .json(json!({ "header": { "subtitle_position": "below", "templates": [
            { "title": [{ "property": "auteur" }], "subtitle": [{ "property": "pages" }] },
        ] } }))
        .await
        .assert_redirect_to("/item-types");
    app.put(format!("/item-types/{}/properties", item_type.id))
        .acting_as(&admin)
        .json(json!({ "properties": [
            { "id": author.id, "label": "Auteur", "slug": "auteur", "kind": "text", "required": true },
        ] }))
        .await
        .assert_redirect_to("/item-types");

    let entries = entries_but_users().await?;
    let updated: Vec<_> = entries
        .iter()
        .filter(|activity| activity.subject_type.as_deref() == Some("item_type"))
        .collect();
    let activity = updated.last().expect("an entry");
    assert_eq!(
        activity.attribute_changes["attributes"]["header"]["templates"],
        json!([{ "title": [entry(author.id)], "subtitle": [] }])
    );
    assert_eq!(
        activity.attribute_changes["attributes"]["layout"],
        json!({ "left": [], "right": [], "wide": [author.id], "fields": {} })
    );

    Ok(())
}

#[laravel::test]
async fn reordering_the_item_types_is_logged_once(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let item_type = books().await?;

    app.put("/item-types/order")
        .acting_as(&admin)
        .json(json!({ "ids": [item_type.id] }))
        .await
        .assert_redirect_to("/item-types");

    let activity = last_entry_but_users().await?;
    assert_eq!(activity.event.as_deref(), Some("reordered"));
    assert_eq!(activity.log_name.as_deref(), Some("item_types"));
    assert_eq!(activity.causer_id.as_deref(), Some(admin.id.to_string().as_str()));

    Ok(())
}

#[laravel::test]
async fn settings_changes_are_logged_without_the_google_secret(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    with_google(None).await?;

    app.put("/settings/general")
        .acting_as(&admin)
        .json(json!({ "locale": "fr" }))
        .await
        .assert_redirect_to("/settings");
    app.delete("/settings/google")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/settings");

    let logged = entries_but_users().await?;
    assert_eq!(logged.len(), 3, "the row's creation is not logged");

    let language = &logged[1];
    assert_eq!(language.log_name.as_deref(), Some("settings"));
    assert_eq!(language.subject_type.as_deref(), Some("setting"));
    assert_eq!(language.causer_id.as_deref(), Some(admin.id.to_string().as_str()));
    assert_eq!(
        language.attribute_changes,
        json!({ "old": { "locale": "en" }, "attributes": { "locale": "fr" } })
    );

    let google = &logged[2];
    assert_eq!(
        google.attribute_changes,
        json!({
            "old": { "google_client_id": "123-abc.apps.googleusercontent.com" },
            "attributes": { "google_client_id": null },
        })
    );
    assert_eq!(google.properties["google_secret_changed"], json!(true));
    assert!(!google.attribute_changes.to_string().contains("secret\""));

    Ok(())
}

#[laravel::test]
async fn code_sign_ins_and_sign_outs_are_logged(app: Application) -> laravel::Result<()> {
    let ada = create!(User::factory() { email: "ada@example.com" }).await?;
    let mail = mail::fake();
    let response = app
        .post("/login/code")
        .form(&login_form(&app, "ada@example.com").await)
        .await;
    let code = last_login_code(&mail);

    app.post("/login")
        .with_cookies_from(&response)
        .form([("code", "WRONG1")])
        .await
        .assert_invalid(&["code"]);
    app.post("/login")
        .with_cookies_from(&response)
        .form([("code", code.as_str())])
        .await
        .assert_redirect_to("/");
    app.post("/logout").acting_as(&ada).await.assert_redirect_to("/login");

    let logged = entries_but_users().await?;
    assert_eq!(logged.len(), 3);

    assert_eq!(logged[0].event.as_deref(), Some("sign_in_refused"));
    assert_eq!(logged[0].causer_type.as_deref(), Some("visitor"));
    assert_eq!(
        logged[0].properties,
        json!({ "method": "code", "email": "ada@example.com", "reason": "code_invalid", "ip": "127.0.0.1" })
    );

    assert_eq!(logged[1].event.as_deref(), Some("signed_in"));
    assert_eq!(logged[1].log_name.as_deref(), Some("security"));
    assert_eq!(logged[1].causer_id.as_deref(), Some(ada.id.to_string().as_str()));
    assert_eq!(logged[1].properties["method"], json!("code"));

    assert_eq!(logged[2].event.as_deref(), Some("signed_out"));
    assert_eq!(logged[2].causer_id.as_deref(), Some(ada.id.to_string().as_str()));

    Ok(())
}

#[laravel::test]
async fn google_sign_ins_and_refusals_are_logged(app: Application) -> laravel::Result<()> {
    let ada = create!(User::factory() { email: "ada@example.com" }).await?;
    with_google(None).await?;
    let before = entries_but_users().await?.len();

    let social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-999").verified_email("stranger@example.com"),
    );
    app.get("/auth/google/callback").await.assert_redirect_to("/login");
    drop(social);

    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123").verified_email("ada@example.com"),
    );
    app.get("/auth/google/callback").await.assert_authenticated_as(&ada);

    let logged = &entries_but_users().await?[before..];
    assert_eq!(logged.len(), 2);
    assert_eq!(logged[0].event.as_deref(), Some("sign_in_refused"));
    assert_eq!(logged[0].properties["reason"], json!("google_unknown"));
    assert_eq!(logged[0].properties["email"], json!("stranger@example.com"));
    assert_eq!(logged[1].event.as_deref(), Some("signed_in"));
    assert_eq!(logged[1].properties["method"], json!("google"));
    assert_eq!(logged[1].causer_id.as_deref(), Some(ada.id.to_string().as_str()));

    Ok(())
}

#[laravel::test]
async fn saving_a_google_client_logs_one_change_without_its_secret(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let _google = google_accepts();

    app.put("/settings/google")
        .acting_as(&admin)
        .form([
            ("client_id", "123-abc.apps.googleusercontent.com"),
            ("client_secret", "first-secret"),
        ])
        .await
        .assert_redirect_to("/settings");

    let logged = entries_but_users().await?;
    assert_eq!(logged.len(), 1);
    assert_eq!(
        logged[0].attribute_changes,
        json!({
            "old": { "google_client_id": null },
            "attributes": { "google_client_id": "123-abc.apps.googleusercontent.com" },
        })
    );
    assert_eq!(logged[0].properties["google_secret_changed"], json!(true));
    assert!(!logged[0].attribute_changes.to_string().contains("first-secret"));

    Ok(())
}

#[laravel::test]
async fn google_accounts_outside_the_workspace_domain_are_logged(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "ada@example.com" }).await?;
    with_google(Some("example.com")).await?;
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123").verified_email("ada@example.com"),
    );

    app.get("/auth/google/callback").await.assert_guest();

    let activity = last_entry_but_users().await?;
    assert_eq!(activity.event.as_deref(), Some("sign_in_refused"));
    assert_eq!(activity.properties["reason"], json!("google_domain"));
    assert_eq!(activity.properties["method"], json!("google"));

    Ok(())
}

#[laravel::test]
async fn codes_tried_after_the_lockout_are_not_logged(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "ada@example.com" }).await?;
    let _mail = mail::fake();
    let response = app
        .post("/login/code")
        .form(&login_form(&app, "ada@example.com").await)
        .await;

    for _ in 0..7 {
        app.post("/login")
            .with_cookies_from(&response)
            .form([("code", "WRONG1")])
            .await
            .assert_invalid(&["code"]);
    }

    assert_eq!(entries_but_users().await?.len(), 5);

    Ok(())
}

#[laravel::test]
async fn each_network_address_gets_at_most_twenty_logged_refusals_an_hour(app: Application) -> laravel::Result<()> {
    let ip = "203.0.113.7".parse().unwrap();
    for _ in 0..25 {
        security_log::sign_in_refused(Some("nobody@example.com"), Method::Code, Reason::CodeInvalid, ip).await?;
    }
    security_log::sign_in_refused(None, Method::Code, Reason::CodeInvalid, "203.0.113.8".parse().unwrap()).await?;

    assert_eq!(entries_but_users().await?.len(), 21);

    app.travel(61.minutes());
    security_log::sign_in_refused(None, Method::Code, Reason::CodeInvalid, ip).await?;
    assert_eq!(entries_but_users().await?.len(), 22);

    Ok(())
}

#[laravel::test]
async fn a_new_google_secret_alone_is_logged_without_its_value(_app: Application) -> laravel::Result<()> {
    let mut settings = Setting::current().await?;
    update!(settings {
        google_client_secret: "first-secret"
    })
    .await?;

    let activity = last_entry_but_users().await?;
    assert_eq!(activity.event.as_deref(), Some("updated"));
    assert_eq!(activity.properties["google_secret_changed"], json!(true));
    assert!(!activity.attribute_changes.to_string().contains("first-secret"));

    Ok(())
}

#[laravel::test]
async fn a_new_order_of_properties_is_logged_once(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let item_type = books().await?;
    let pages = create!(item_type.properties() {
        label: "Pages",
        slug: "pages",
        kind: PropertyKind::Number,
        required: false,
        position: 1,
    })
    .await?;
    let author = item_type
        .properties()
        .filter(ItemTypeProperty::slug.eq("auteur"))
        .first_or_fail()
        .await?;
    let field = |property: &ItemTypeProperty| {
        json!({
            "id": property.id,
            "label": property.label,
            "slug": property.slug,
            "kind": property.kind,
            "required": property.required,
        })
    };
    let fields =
        |first: &ItemTypeProperty, second: &ItemTypeProperty| json!({ "properties": [field(first), field(second)] });
    let before = entries_but_users().await?.len();

    app.put(format!("/item-types/{}/properties", item_type.id))
        .acting_as(&admin)
        .json(fields(&author, &pages))
        .await
        .assert_redirect_to("/item-types");
    assert_eq!(entries_but_users().await?.len(), before, "the same order logs nothing");

    app.put(format!("/item-types/{}/properties", item_type.id))
        .acting_as(&admin)
        .json(fields(&pages, &author))
        .await
        .assert_redirect_to("/item-types");

    let logged = &entries_but_users().await?[before..];
    assert_eq!(logged.len(), 1);
    assert_eq!(logged[0].event.as_deref(), Some("properties_reordered"));
    assert_eq!(logged[0].subject_type.as_deref(), Some("item_type"));
    assert_eq!(logged[0].properties["name"], json!("Livres"));

    Ok(())
}

#[laravel::test]
async fn the_log_filters_by_author_other_than_a_user(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    activity_log::as_author(Author::Console, Entry::new(LogName::Settings, "updated").record()).await?;
    activity_log::as_author(
        Author::Visitor,
        Entry::new(LogName::Security, "sign_in_refused").record(),
    )
    .await?;

    app.get("/activity-log?author=console")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("entries.data", 1)
        .equals("entries.data.0.causer_type", "console")
        .equals("filters.author", "console");

    app.get("/activity-log?author=visitor")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("entries.data", 1)
        .equals("entries.data.0.event", "sign_in_refused");

    app.get("/activity-log?author=nobody")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("entries.data", 3)
        .equals("filters.author", json!(null));

    Ok(())
}

#[laravel::test]
async fn the_page_gets_the_names_of_item_and_entity_types_by_id(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let item_type = books().await?;
    let entity_type = authors().await?;

    app.get("/activity-log")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("itemTypes.0.id", item_type.id.to_string())
        .equals("itemTypes.0.plural", "Livres")
        .equals("entityTypes.0.id", entity_type.id.to_string())
        .equals("entityTypes.0.plural", "Auteurs");

    Ok(())
}

#[laravel::test]
async fn entity_types_have_their_own_log(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    books().await?;
    let authors = authors().await?;
    let path = format!("/entity-types/{}", authors.id);
    let name = authors.properties().first_or_fail().await?;
    let name = json!({ "id": name.id, "label": "Nom", "slug": "nom", "kind": "text", "required": true });
    let birth = json!({ "label": "Naissance", "slug": "naissance", "kind": "number", "required": false });

    app.put(format!("{path}/properties"))
        .acting_as(&admin)
        .json(json!({ "properties": [name, birth] }))
        .await
        .assert_redirect_to("/entity-types");
    let id = authors
        .properties()
        .filter(EntityTypeProperty::slug.eq("naissance"))
        .first_or_fail()
        .await?
        .id;
    let birth = json!({ "id": id, "label": "Naissance", "slug": "naissance", "kind": "number", "required": false });
    app.put(format!("{path}/properties"))
        .acting_as(&admin)
        .json(json!({ "properties": [birth, name] }))
        .await
        .assert_redirect_to("/entity-types");
    // The same layout twice logs one entry.
    for _ in 0..2 {
        app.put(format!("{path}/layout"))
            .acting_as(&admin)
            .json(json!({ "layout": { "list": ["naissance"] } }))
            .await
            .assert_redirect_to("/entity-types");
    }
    app.put(format!("{path}/header"))
        .acting_as(&admin)
        .json(json!({ "header": { "subtitle_position": "above", "templates": [
            { "title": [{ "property": "nom" }] },
        ] } }))
        .await
        .assert_redirect_to("/entity-types");
    app.put("/entity-types/order")
        .acting_as(&admin)
        .json(json!({ "ids": [authors.id] }))
        .await
        .assert_redirect_to("/entity-types");
    app.delete(&path)
        .acting_as(&admin)
        .await
        .assert_redirect_to("/entity-types");

    let entries: Vec<_> = entries_but_users()
        .await?
        .into_iter()
        .filter(|activity| activity.log_name.as_deref() == Some("entity_types"))
        .collect();
    let logged: Vec<_> = entries
        .iter()
        .map(|activity| {
            (
                activity.subject_type.as_deref().unwrap_or_default(),
                activity.event.as_deref().unwrap_or_default(),
                activity.properties["name"].as_str().unwrap_or_default(),
            )
        })
        .collect();
    assert_eq!(
        logged,
        [
            ("entity_type", "created", "Auteurs"),
            ("entity_type_property", "created", "Nom"),
            ("entity_type_property", "created", "Naissance"),
            ("entity_type", "properties_reordered", "Auteurs"),
            ("entity_type", "updated", "Auteurs"),
            ("entity_type", "updated", "Auteurs"),
            ("", "reordered", ""),
            ("entity_type_property", "deleted", "Naissance"),
            ("entity_type_property", "deleted", "Nom"),
            ("entity_type", "deleted", "Auteurs"),
        ]
    );
    assert_eq!(entries[2].properties["entity_type_id"], json!(authors.id.to_string()));
    assert_eq!(entries[2].causer_id.as_deref(), Some(admin.id.to_string().as_str()));
    assert_eq!(
        entries[4].attribute_changes,
        json!({ "old": { "layout": null }, "attributes": { "layout": { "list": [id], "fields": {} } } })
    );
    assert_eq!(
        entries[5].attribute_changes["attributes"]["header"]["subtitle_position"],
        json!("above")
    );

    app.get("/activity-log?log=entity_types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("entries.data", entries.len());

    Ok(())
}

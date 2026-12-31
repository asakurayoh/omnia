use app::actions::memberships::{self, invitations};
use app::mail::{FirstManagerInvitation, FromSite};
use app::models::{JournalEntry, Role, Space, SpaceState, User};
use app::support::locale::Locale;
use app::testing::{create_committing, install, journal, rebuild_database, routes};
use laravel::http::Method;
use laravel::mail;
use laravel::model::create;
use laravel::str;
use laravel::task;
use laravel::testing::TestResponse;
use serde_json::Value;
use tenancy::testing::prelude::*;

/// The form of a new space. The one of an existing space ignores the manager.
fn form<'a>(name: &'a str, address: &'a str, language: &'a str) -> [(&'a str, &'a str); 4] {
    [
        ("name", name),
        ("address", address),
        ("language", language),
        ("manager_email", "sam@example.com"),
    ]
}

#[laravel::test]
async fn the_administration_does_not_exist_for_others(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let ann = User::factory().create().await?;
    let space = Space::factory().create().await?;

    let pages: Vec<_> = routes(&app)
        .await?
        .into_iter()
        .filter(|(_, uri)| uri.starts_with("/admin"))
        .map(|(method, uri)| {
            let path = uri
                .replace("{space}", &space.id.to_string())
                .replace("{request}", &str::ulid().to_string());
            (method, path)
        })
        .collect();
    assert!(pages.len() >= 33, "{pages:?}");

    for (method, path) in pages {
        app.request(method.clone(), &path)
            .acting_as(&ann)
            .await
            .assert_not_found();
        if method == Method::GET {
            app.get(&path).await.assert_redirect_to("/login");
        }
    }

    Ok(())
}

#[laravel::test]
async fn the_list_shows_every_space(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::Fr).await?;
    let club = create!(Space::factory().closed() { name: "Club", address: "club" }).await?;
    create!(Space::factory() { name: "Famille", address: "famille" }).await?;

    app.get("/admin/spaces")
        .acting_as(&ann)
        .await
        .assert_redirect_to("/admin/espaces");
    app.get("/admin/espaces")
        .acting_as(&ann)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Spaces/Index")
        .satisfies("spaces", |spaces: Vec<Value>| spaces.len() == 2)
        .equals(
            "spaces.0",
            json!({
                "id": club.id,
                "name": "Club",
                "address": "club",
                "language": "fr",
                "state": "closed",
                "eraseOn": null,
                "canRestore": false,
                "managers": [],
                "members": 0,
                "invitation": null,
                "requests": [],
                "links": {
                    "edit": format!("/admin/espaces/{}", club.id),
                    "closure": format!("/admin/espaces/{}/fermeture", club.id),
                    "manager": format!("/admin/espaces/{}/responsable", club.id),
                    "deletion": format!("/admin/espaces/{}/suppression", club.id),
                    "visit": format!("/admin/espaces/{}/visite", club.id),
                },
            }),
        );

    Ok(())
}

#[laravel::test]
async fn both_languages_of_a_page_with_an_id_lead_to_the_right_one(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let club = Space::factory().create().await?;

    app.get(format!("/admin/espaces/{}", club.id))
        .acting_as(&ann)
        .await
        .assert_redirect_to(format!("/admin/spaces/{}", club.id));
    app.get("/admin/espaces/a%2Fb%3F%0A")
        .acting_as(&ann)
        .await
        .assert_redirect_to("/admin/spaces/a%2Fb%3F%0A");

    Ok(())
}

#[laravel::test]
async fn a_superadmin_creates_a_space() -> laravel::Result<()> {
    let app = create_committing("test_admin_create");

    app.scope(async || {
        rebuild_database(&app).await;
        let ann = install(Locale::En).await?;
        let mail = mail::fake();

        let created = app
            .post("/admin/spaces")
            .acting_as(&ann)
            .form(form("Famille Roy", " Famille-Roy ", "fr"))
            .await;
        created.assert_redirect_to("/admin/spaces");
        app.get("/admin/spaces")
            .with_cookies_from(&created)
            .acting_as(&ann)
            .await
            .assert_inertia()
            .flash("toast", "The space was created, and its manager invited.");
        mail.assert_queued_where::<FromSite<FirstManagerInvitation>>(|sent| {
            sent.has_to("sam@example.com") && sent.subject() == "Prends en charge « Famille Roy » sur Omnia"
        });

        let space = Space::query().first_or_fail().await?;
        assert_eq!(
            (space.name.as_str(), space.address.as_str(), space.language, space.state),
            ("Famille Roy", "famille-roy", Locale::Fr, SpaceState::Open)
        );
        assert_eq!(
            journal(&space).await?,
            [
                (
                    Some(ann.name.clone()),
                    "space.created".to_owned(),
                    json!({ "name": "Famille Roy", "address": "famille-roy", "language": "fr" })
                ),
                (
                    Some(ann.name),
                    "invitation.sent".to_owned(),
                    json!({ "email": "sam@example.com", "role": "manager" })
                ),
            ]
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_superadmin_changes_a_space() -> laravel::Result<()> {
    let app = create_committing("test_admin_change");

    app.scope(async || {
        rebuild_database(&app).await;
        let ann = install(Locale::En).await?;
        let space = create!(Space::factory() { name: "Famille", address: "famille" }).await?;
        let save = async |choices| {
            app.put(format!("/admin/spaces/{}", space.id))
                .acting_as(&ann)
                .form(choices)
                .await
                .assert_redirect_to("/admin/spaces");
        };

        save(form("Famille", "tribu", "en")).await;
        // Nothing changes, so nothing is written...
        save(form("Famille", "tribu", "en")).await;

        let space = Space::find_or_fail(space.id).await?;
        assert_eq!((space.address.as_str(), space.language), ("tribu", Locale::En));
        assert_eq!(
            journal(&space).await?,
            [(
                Some(ann.name.clone()),
                "space.changed".to_owned(),
                json!({
                    "address": { "from": "famille", "to": "tribu" },
                    "language": { "from": "fr", "to": "en" },
                })
            )]
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn only_a_manager_confirms_the_language(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let new = create!(Space::factory().unconfirmed() { address: "new" }).await?;
    let old = create!(Space::factory() { address: "old" }).await?;

    for (space, confirmed) in [(&new, false), (&old, true)] {
        app.put(format!("/admin/spaces/{}", space.id))
            .acting_as(&ann)
            .form(form("Club", &space.address, "en"))
            .await
            .assert_redirect_to("/admin/spaces");

        let space = Space::find_or_fail(space.id).await?;
        assert_eq!((space.language, space.language_confirmed), (Locale::En, confirmed));
    }

    Ok(())
}

#[laravel::test]
async fn a_superadmin_closes_and_reopens_a_space() -> laravel::Result<()> {
    let app = create_committing("test_admin_closure");

    app.scope(async || {
        rebuild_database(&app).await;
        let ann = install(Locale::En).await?;
        let space = Space::factory().create().await?;
        let closure = format!("/admin/spaces/{}/closure", space.id);

        for _ in 0..2 {
            app.post(&closure)
                .acting_as(&ann)
                .await
                .assert_redirect_to("/admin/spaces");
        }
        assert_eq!(Space::find_or_fail(space.id).await?.state, SpaceState::Closed);

        app.delete(&closure)
            .acting_as(&ann)
            .await
            .assert_redirect_to("/admin/spaces");
        assert_eq!(Space::find_or_fail(space.id).await?.state, SpaceState::Open);

        let actions: Vec<_> = journal(&space)
            .await?
            .into_iter()
            .map(|(_, action, _)| action)
            .collect();
        assert_eq!(actions, ["space.closed", "space.reopened"]);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn an_invalid_form_says_why(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    create!(Space::factory() { address: "club" }).await?;
    let mail = mail::fake();
    let create = async |choices| -> TestResponse { app.post("/admin/spaces").acting_as(&ann).form(choices).await };

    create(form("", "", "de"))
        .await
        .assert_invalid(&["name", "address", "language"]);
    let too_long = "a".repeat(41);
    for address in ["a", "été", "a_b", "-ab", "ab-", "a b", "a.b", &too_long] {
        create(form("Famille", address, "fr"))
            .await
            .assert_invalid_messages(&[("address", "Use 2 to 40 characters")]);
    }
    for address in ["admin", "connexion", "login", "upton"] {
        create(form("Famille", address, "fr"))
            .await
            .assert_invalid_messages(&[("address", "This address is reserved.")]);
    }
    create(form("Famille", "Club", "fr"))
        .await
        .assert_invalid_messages(&[("address", "Another space has this address.")]);
    create(form("Two\nlines", "famille", "fr"))
        .await
        .assert_invalid(&["name"]);
    for email in ["", "sam", "sam@"] {
        let mut choices = form("Famille", "famille", "fr");
        choices[3].1 = email;
        create(choices).await.assert_invalid(&["manager_email"]);
    }
    assert_eq!(Space::query().count().await?, 1);
    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn a_space_cannot_take_the_address_of_another(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    create!(Space::factory() { address: "club" }).await?;
    let family = create!(Space::factory() { address: "famille" }).await?;

    app.put(format!("/admin/spaces/{}", family.id))
        .acting_as(&ann)
        .form(form("Famille", "club", "fr"))
        .await
        .assert_invalid_messages(&[("address", "Another space has this address.")]);
    assert_eq!(Space::find_or_fail(family.id).await?.address, "famille");

    Ok(())
}

#[laravel::test]
async fn only_one_space_gets_an_address_asked_for_twice_at_the_same_time() -> laravel::Result<()> {
    let app = create_committing("test_admin_race");

    app.scope(async || {
        rebuild_database(&app).await;
        let ann = install(Locale::En).await?;
        let _mail = mail::fake();

        let answers = task::map([1, 2, 3, 4], 4, async |_| {
            let answer = app
                .post("/admin/spaces")
                .acting_as(&ann)
                .form(form("Famille", "famille", "fr"))
                .await;
            let created = answer
                .header("location")
                .is_some_and(|location| location.ends_with("/admin/spaces"));
            if !created {
                answer.assert_invalid(&["address"]);
            }
            Ok::<_, laravel::Error>(created)
        })
        .await?;

        assert_eq!(answers.into_iter().filter(|created| *created).count(), 1);
        assert_eq!(Space::query().count().await?, 1);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn reopening_gives_everything_back_to_the_members() -> laravel::Result<()> {
    let app = create_committing("test_admin_reopening");

    app.scope(async || {
        rebuild_database(&app).await;
        let superadmin = install(Locale::En).await?;
        let family = create!(Space::factory() { address: "famille" }).await?;
        let ann = User::factory().create().await?;
        memberships::add(&ann, &family, Role::Member).await?;
        family
            .run(async { create!(JournalEntry { action: "invited" }).await })
            .await?;
        let closure = format!("/admin/spaces/{}/closure", family.id);

        app.post(&closure).acting_as(&superadmin).await;
        app.get("/famille")
            .acting_as(&ann)
            .await
            .assert_inertia()
            .component("Spaces/Closed");

        app.delete(&closure).acting_as(&superadmin).await;
        app.get("/famille")
            .acting_as(&ann)
            .await
            .assert_ok()
            .assert_inertia()
            .component("Spaces/Show");
        let actions: Vec<_> = journal(&family)
            .await?
            .into_iter()
            .map(|(_, action, _)| action)
            .collect();
        assert_eq!(actions, ["invited", "space.closed", "space.reopened"]);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_superadmin_corrects_sends_again_and_cancels(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let family = Space::factory().create().await?;
    let mail = mail::fake();
    let (edit, manager) = (
        format!("/admin/spaces/{}", family.id),
        format!("/admin/spaces/{}/manager", family.id),
    );
    let invite =
        async |email: &str| -> TestResponse { app.post(&manager).acting_as(&ann).form([("email", email)]).await };

    invite("sam").await.assert_invalid(&["email"]);
    invite("sma@example.com").await.assert_redirect_to(&edit);
    invite("Sam@Example.com").await.assert_redirect_to(&edit);
    app.put(&manager).acting_as(&ann).await.assert_redirect_to(&edit);
    app.get(&edit)
        .acting_as(&ann)
        .await
        .assert_inertia()
        .component("Admin/Spaces/Edit")
        .equals("space.invitation.email", "sam@example.com")
        .equals("space.invitation.expired", false);
    mail.assert_queued_times::<FromSite<FirstManagerInvitation>>(3);

    app.delete(&manager).acting_as(&ann).await.assert_redirect_to(&edit);
    assert!(invitations::waiting(&family).await?.is_empty());
    let gone = app.put(&manager).acting_as(&ann).await;
    app.get(&edit)
        .acting_as(&ann)
        .with_cookies_from(&gone)
        .await
        .assert_inertia()
        .flash("toast", "This invitation no longer waits.");

    Ok(())
}

#[laravel::test]
async fn the_superadmin_can_no_longer_invite_once_there_is_a_manager(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let family = Space::factory().create().await?;
    let sam = User::factory().create().await?;
    memberships::add(&sam, &family, Role::Manager).await?;
    let _mail = mail::fake();
    // An invitation from the manager isn't the superadmin's business...
    let theirs = invitations::invite(&sam, &family, "lou@example.com", Role::Manager)
        .await?
        .unwrap();
    let manager = format!("/admin/spaces/{}/manager", family.id);

    app.post(&manager)
        .acting_as(&ann)
        .form([("email", "kim@example.com")])
        .await
        .assert_invalid_messages(&[("email", "The space has a manager")]);
    for request in [app.put(&manager), app.delete(&manager)] {
        request
            .acting_as(&ann)
            .await
            .assert_redirect_to(format!("/admin/spaces/{}", family.id));
    }

    let waiting = invitations::waiting(&family).await?;
    assert_eq!((waiting.len(), waiting[0].id), (1, theirs.id));

    Ok(())
}

#[laravel::test]
async fn the_list_shows_the_managers_the_members_or_the_invitation(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let club = create!(Space::factory() { name: "Club" }).await?;
    let family = create!(Space::factory() { name: "Family" }).await?;
    for (name, role) in [("Sam", Role::Manager), ("Kim", Role::Manager), ("Lou", Role::Reader)] {
        let user = create!(User::factory() { name: name }).await?;
        memberships::add(&user, &family, role).await?;
    }
    let _mail = mail::fake();
    invitations::invite_first_manager(&ann, &club, "eve@example.com")
        .await?
        .unwrap();
    invitations::invite(&ann, &family, "max@example.com", Role::Manager)
        .await?
        .unwrap();

    app.get("/admin/spaces")
        .acting_as(&ann)
        .await
        .assert_inertia()
        .equals("spaces.0.managers", json!([]))
        .equals("spaces.0.members", 0)
        .equals("spaces.0.invitation.email", "eve@example.com")
        .equals("spaces.1.managers", json!(["Kim", "Sam"]))
        .equals("spaces.1.members", 3)
        .equals("spaces.1.invitation", Value::Null);

    Ok(())
}

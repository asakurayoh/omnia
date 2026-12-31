//! Superadmins in a space that they don't belong to. These tests commit what they write, each to a database of its own:
//! see `create_committing`.

use app::actions::memberships::{self, invitations, manager_requests};
use app::actions::{space_deletion, spaces, superadmins, visits};
use app::models::{JournalEntry, ManagerChange, Role, Space, SpaceState, User, Visit};
use app::support::journal::{details, title};
use app::support::locale::Locale;
use app::testing::{create_committing, install, rebuild_database};
use laravel::http::Method;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::time::ToSpan;
use laravel::{lang, mail, task};
use tenancy::testing::prelude::*;

/// A space in French at `/famille`, whose manager is Sam, and an installation in English, whose superadmin is Ann.
struct Family {
    ann: User,
    sam: User,
    space: Space,
}

async fn family(app: &Application) -> laravel::Result<Family> {
    rebuild_database(app).await;
    let mut ann = install(Locale::En).await?;
    update!(ann { name: "Ann" }).await?;
    let space = create!(Space::factory() { address: "famille", name: "Famille" }).await?;
    let sam = create!(User::factory() { name: "Sam", email: "sam@example.com" }).await?;
    memberships::add(&sam, &space, Role::Manager).await?;

    Ok(Family { ann, sam, space })
}

fn visit_of(space: &Space) -> String {
    format!("/admin/spaces/{}/visit", space.id)
}

async fn enter(app: &Application, user: &User, space: &Space) -> TestResponse {
    app.post(visit_of(space)).acting_as(user).await
}

/// Who did what, and whether it is marked as made during a visit. The oldest entry first.
async fn entries(space: &Space) -> laravel::Result<Vec<(String, String, bool)>> {
    let entries = space
        .run(async { JournalEntry::query().order_by(JournalEntry::position).get().await })
        .await?;

    Ok(entries
        .into_iter()
        .map(|entry| (entry.user_name.unwrap_or_default(), entry.action, entry.during_visit))
        .collect())
}

/// Why the last visit of the space ended, and at what time.
async fn end(space: &Space) -> laravel::Result<(String, laravel::time::Timestamp)> {
    let entry = space
        .run(async {
            JournalEntry::query()
                .filter(JournalEntry::action.eq("visit.ended"))
                .order_by(JournalEntry::position.desc())
                .first_or_fail()
                .await
        })
        .await?;

    Ok((entry.details["end"].as_str().unwrap().to_owned(), entry.created_at))
}

fn entry(who: &str, action: &str, during_visit: bool) -> (String, String, bool) {
    (who.to_owned(), action.to_owned(), during_visit)
}

#[laravel::test]
async fn a_visitor_has_the_rights_of_a_manager_without_being_a_member() -> laravel::Result<()> {
    let app = create_committing("test_visits_rights");

    app.scope(async || {
        let Family { ann, sam, space } = family(&app).await?;
        app.get("/famille").acting_as(&ann).await.assert_not_found();

        enter(&app, &ann, &space).await.assert_redirect_to("/famille");

        app.get("/famille")
            .acting_as(&ann)
            .await
            .assert_ok()
            .assert_inertia()
            .component("Spaces/Show")
            .equals("currentSpace.role", "manager")
            .equals("currentSpace.leaveVisit", format!("/admin/espaces/{}/visite", space.id))
            .equals("currentSpace.links.leave", json!(null));
        app.get("/famille/reglages").acting_as(&ann).await.assert_ok();
        app.get("/famille/membres")
            .acting_as(&ann)
            .await
            .assert_ok()
            .assert_inertia()
            .has_count("members", 1)
            // Nobody can ask for a change of the last manager...
            .equals("members.0.ask", json!(null));
        assert_eq!(memberships::role(&ann, &space).await?, None);
        // Nor among the spaces that they can choose from...
        app.get("/")
            .acting_as(&ann)
            .await
            .assert_inertia()
            .has_count("spaces", 0);
        app.get("/famille")
            .acting_as(&sam)
            .await
            .assert_inertia()
            .equals("currentSpace.leaveVisit", json!(null));

        Ok(())
    })
    .await
}

#[laravel::test]
async fn only_a_superadmin_can_enter_and_only_from_the_administration() -> laravel::Result<()> {
    let app = create_committing("test_visits_entrance");

    app.scope(async || {
        let Family { ann, sam, mut space } = family(&app).await?;

        app.post(visit_of(&space)).await.assert_redirect_to("/login");
        for method in [Method::POST, Method::DELETE] {
            app.request(method, visit_of(&space))
                .acting_as(&sam)
                .await
                .assert_not_found();
        }
        update!(space {
            erase_at: laravel::now().timestamp() + Space::TIME_TO_RESTORE
        })
        .await?;
        enter(&app, &ann, &space).await.assert_not_found();

        assert_eq!(Visit::query().count().await?, 0);
        assert_eq!(entries(&space).await?, []);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_visit_marks_its_changes_until_the_visitor_leaves() -> laravel::Result<()> {
    let app = create_committing("test_visits_journal");

    app.scope(async || {
        let Family { ann, sam, space } = family(&app).await?;
        let _mail = mail::fake();
        let save = async |user: &User, name: &str| {
            app.put("/famille/reglages")
                .acting_as(user)
                .form([("name", name), ("language", "fr")])
                .await
                .assert_redirect_to("/famille/reglages");
        };

        enter(&app, &ann, &space).await;
        save(&ann, "Tribu").await;
        app.post("/famille/membres/invitations")
            .acting_as(&ann)
            .form([("email", "lou@example.com"), ("role", "reader")])
            .await
            .assert_redirect_to("/famille/membres");
        save(&sam, "Famille").await;
        // Again, it is the same visit...
        enter(&app, &ann, &space).await.assert_redirect_to("/famille");
        app.delete(visit_of(&space))
            .acting_as(&ann)
            .await
            .assert_redirect_to("/admin/spaces");
        // Twice, it already ended...
        app.delete(visit_of(&space)).acting_as(&ann).await;

        app.get("/famille").acting_as(&ann).await.assert_not_found();
        assert_eq!(
            entries(&space).await?,
            [
                entry("Ann", "visit.started", false),
                entry("Ann", "space.changed", true),
                entry("Ann", "invitation.sent", true),
                entry("Sam", "space.changed", false),
                entry("Ann", "visit.ended", false),
            ]
        );
        assert_eq!(end(&space).await?.0, "departure");
        app.get("/famille/journal")
            .acting_as(&sam)
            .await
            .assert_inertia()
            .equals("entries.0.what", "Visite d'un administrateur du site terminée")
            .equals("entries.0.details", json!([{ "label": "Raison", "value": "Départ" }]))
            .equals("entries.1.duringVisit", false)
            .equals("entries.3.duringVisit", true);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn after_an_hour_the_next_request_is_refused_and_says_so() -> laravel::Result<()> {
    let app = create_committing("test_visits_hour");

    app.scope(async || {
        let Family { ann, space, .. } = family(&app).await?;
        enter(&app, &ann, &space).await;
        let expires_at = Visit::query().first_or_fail().await?.expires_at;

        app.travel(59.minutes());
        app.get("/famille").acting_as(&ann).await.assert_ok();
        app.travel(1.minutes());
        app.put("/famille/reglages")
            .acting_as(&ann)
            .form([("name", "Tribu"), ("language", "fr")])
            .await
            .assert_forbidden()
            .assert_see_html("Your visit is over · Omnia</title>")
            .assert_inertia()
            .component("Spaces/VisitOver")
            .equals("space", "Famille")
            .missing("currentSpace");

        // Said once, the space is as unknown as before...
        app.get("/famille").acting_as(&ann).await.assert_not_found();
        assert_eq!(Space::find_or_fail(space.id).await?.name, "Famille");
        assert_eq!(
            entries(&space).await?,
            [entry("Ann", "visit.started", false), entry("Ann", "visit.ended", false)]
        );
        assert_eq!(end(&space).await?, ("hour".to_owned(), expires_at));

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_journal_shows_the_end_even_if_the_visitor_never_comes_back() -> laravel::Result<()> {
    let app = create_committing("test_visits_forgotten");

    app.scope(async || {
        let Family { ann, sam, space } = family(&app).await?;
        enter(&app, &ann, &space).await;
        let expires_at = Visit::query().first_or_fail().await?.expires_at;
        app.travel(2.hours());

        for _ in 0..2 {
            app.get("/famille/journal")
                .acting_as(&sam)
                .await
                .assert_inertia()
                .has_count("entries", 2)
                .equals(
                    "entries.0.details",
                    json!([{ "label": "Raison", "value": "Fin de l'heure permise" }]),
                );
        }
        assert_eq!(end(&space).await?, ("hour".to_owned(), expires_at));
        // The visitor is still told, without a second entry...
        app.get("/famille").acting_as(&ann).await.assert_forbidden();
        assert_eq!(entries(&space).await?.len(), 2);

        // An end that nobody read comes before the next change...
        enter(&app, &ann, &space).await;
        app.travel(2.hours());
        app.post(format!("/admin/spaces/{}/closure", space.id))
            .acting_as(&ann)
            .await;
        assert_eq!(
            entries(&space).await?[2..],
            [
                entry("Ann", "visit.started", false),
                entry("Ann", "visit.ended", false),
                entry("Ann", "space.closed", false),
            ]
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn two_requests_write_the_end_once() -> laravel::Result<()> {
    let app = create_committing("test_visits_race");

    app.scope(async || {
        let Family { ann, space, .. } = family(&app).await?;
        enter(&app, &ann, &space).await;
        app.travel(1.hours());

        task::map([(); 4], 4, async |()| visits::end_overdue(&space).await).await?;

        assert_eq!(entries(&space).await?.len(), 2);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_visit_opens_no_other_space() -> laravel::Result<()> {
    let app = create_committing("test_visits_other_space");

    app.scope(async || {
        let Family { ann, sam, space } = family(&app).await?;
        let club = create!(Space::factory() { address: "club" }).await?;
        let kim = create!(User::factory().superadmin() { name: "Kim" }).await?;
        enter(&app, &ann, &space).await;

        for path in ["/club", "/club/journal", "/club/reglages"] {
            app.get(path).acting_as(&ann).await.assert_not_found();
        }
        // Nor to another superadmin...
        app.get("/famille").acting_as(&kim).await.assert_not_found();

        enter(&app, &ann, &club).await.assert_redirect_to("/club");
        app.get("/club").acting_as(&ann).await.assert_ok();
        app.get("/famille").acting_as(&ann).await.assert_not_found();
        assert_eq!(end(&space).await?.0, "departure");
        // A page left open leaves only its own space...
        app.delete(visit_of(&space)).acting_as(&ann).await;
        app.get("/club").acting_as(&ann).await.assert_ok();
        app.get("/famille").acting_as(&sam).await.assert_ok();

        Ok(())
    })
    .await
}

#[laravel::test]
async fn without_the_superadmin_right_the_visit_ends() -> laravel::Result<()> {
    let app = create_committing("test_visits_right");

    app.scope(async || {
        let Family { mut ann, space, .. } = family(&app).await?;
        User::factory().superadmin().create().await?;
        enter(&app, &ann, &space).await;

        superadmins::revoke(&ann.email).await?;
        ann.refresh().await?;

        app.get("/famille").acting_as(&ann).await.assert_not_found();
        assert_eq!(end(&space).await?.0, "right");
        // The right doesn't bring the visit back...
        superadmins::grant(&ann.email).await?;
        ann.refresh().await?;
        app.get("/famille").acting_as(&ann).await.assert_not_found();

        // Even when the right is taken away in the database itself...
        enter(&app, &ann, &space).await;
        update!(ann { superadmin: false }).await?;
        app.get("/famille").acting_as(&ann).await.assert_not_found();

        Ok(())
    })
    .await
}

#[laravel::test]
async fn once_the_hour_passed_it_is_always_the_reason() -> laravel::Result<()> {
    let app = create_committing("test_visits_reason");

    app.scope(async || {
        let Family { ann, space, .. } = family(&app).await?;
        User::factory().superadmin().create().await?;

        enter(&app, &ann, &space).await;
        app.travel(1.hours());
        app.delete(visit_of(&space)).acting_as(&ann).await;
        assert_eq!(end(&space).await?.0, "hour");

        enter(&app, &ann, &space).await;
        let expires_at = Visit::query().first_or_fail().await?.expires_at;
        app.travel(1.hours());
        superadmins::revoke(&ann.email).await?;
        assert_eq!(end(&space).await?, ("hour".to_owned(), expires_at));

        Ok(())
    })
    .await
}

#[laravel::test]
async fn entering_two_spaces_at_once_leaves_one_visit() -> laravel::Result<()> {
    let app = create_committing("test_visits_entrance_race");

    app.scope(async || {
        let Family { ann, space, .. } = family(&app).await?;
        let club = create!(Space::factory() { address: "club" }).await?;

        task::map([&space, &club], 2, async |space| visits::enter(&ann, space).await).await?;

        assert_eq!(Visit::query().count().await?, 1);
        let ended = [end(&space).await, end(&club).await];
        assert_eq!(ended.iter().filter(|end| end.is_ok()).count(), 1);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_visit_of_a_space_deleted_then_restored_still_ends() -> laravel::Result<()> {
    let app = create_committing("test_visits_restored");

    app.scope(async || {
        let Family { ann, space, .. } = family(&app).await?;
        let _mail = mail::fake();
        enter(&app, &ann, &space).await;
        space_deletion::delete(&ann, &space, "Famille").await?.unwrap();
        app.travel(2.hours());

        assert!(space_deletion::restore(&ann, &space).await?);

        let actions: Vec<_> = entries(&space)
            .await?
            .into_iter()
            .map(|(_, action, _)| action)
            .collect();
        assert_eq!(
            actions,
            ["visit.started", "space.deleted", "visit.ended", "space.restored"]
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_member_opens_an_open_space_with_their_own_role() -> laravel::Result<()> {
    let app = create_committing("test_visits_member");

    app.scope(async || {
        let Family { ann, space, .. } = family(&app).await?;
        let mut club = create!(Space::factory() { address: "club" }).await?;
        memberships::add(&ann, &club, Role::Reader).await?;
        enter(&app, &ann, &space).await;

        enter(&app, &ann, &club).await.assert_redirect_to("/club");

        app.get("/club")
            .acting_as(&ann)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("currentSpace.role", "reader")
            .equals("currentSpace.leaveVisit", json!(null));
        app.get("/club/journal").acting_as(&ann).await.assert_forbidden();
        assert_eq!(entries(&club).await?, []);
        app.get("/famille").acting_as(&ann).await.assert_not_found();

        // Closed, it opens to nobody but a visitor...
        update!(club {
            state: SpaceState::Closed
        })
        .await?;
        enter(&app, &ann, &club).await;
        app.get("/club")
            .acting_as(&ann)
            .await
            .assert_inertia()
            .component("Spaces/Show")
            .equals("currentSpace.role", "manager");

        // Once it reopens, they are a member like any other...
        update!(club {
            state: SpaceState::Open
        })
        .await?;
        app.get("/club")
            .acting_as(&ann)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("currentSpace.role", "reader")
            .equals("currentSpace.leaveVisit", json!(null));
        assert_eq!(end(&club).await?.0, "membership");

        // Also when they enter it again before opening one of its pages...
        update!(club {
            state: SpaceState::Closed
        })
        .await?;
        enter(&app, &ann, &club).await;
        update!(club {
            state: SpaceState::Open
        })
        .await?;
        enter(&app, &ann, &club).await.assert_redirect_to("/club");
        assert_eq!(Visit::query().count().await?, 0);
        assert_eq!(
            entries(&club).await?[2..],
            [entry("Ann", "visit.started", false), entry("Ann", "visit.ended", false)]
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_visitor_enters_a_closed_space_but_not_one_being_deleted() -> laravel::Result<()> {
    let app = create_committing("test_visits_closed");

    app.scope(async || {
        let Family { ann, sam, mut space } = family(&app).await?;
        update!(space {
            state: SpaceState::Closed
        })
        .await?;

        enter(&app, &ann, &space).await;

        app.get("/famille/journal").acting_as(&ann).await.assert_ok();
        app.get("/famille")
            .acting_as(&sam)
            .await
            .assert_inertia()
            .component("Spaces/Closed");

        update!(space {
            erase_at: laravel::now().timestamp() + Space::TIME_TO_RESTORE
        })
        .await?;
        app.get("/famille/journal").acting_as(&ann).await.assert_not_found();

        Ok(())
    })
    .await
}

#[laravel::test]
async fn what_only_makes_sense_for_members_is_hidden_from_a_visitor() -> laravel::Result<()> {
    let app = create_committing("test_visits_members_only");

    app.scope(async || {
        let Family { ann, sam, mut space } = family(&app).await?;
        update!(space {
            language_confirmed: false
        })
        .await?;
        enter(&app, &ann, &space).await;

        for (method, path) in [
            (Method::GET, "/famille/quitter"),
            (Method::POST, "/famille/quitter"),
            (Method::GET, "/famille/langue"),
            (Method::PUT, "/famille/langue"),
        ] {
            app.request(method, path).acting_as(&ann).await.assert_not_found();
        }
        // The page of the error keeps the banner...
        app.get("/famille/quitter")
            .acting_as(&ann)
            .await
            .assert_inertia()
            .component("Error")
            .has("currentSpace.leaveVisit");
        // The managers still have to choose the language, even after a change by a visitor...
        app.get("/famille").acting_as(&ann).await.assert_ok();
        app.put("/famille/reglages")
            .acting_as(&ann)
            .form([("name", "Tribu"), ("language", "fr")])
            .await
            .assert_redirect_to("/famille/reglages");
        app.get("/famille")
            .acting_as(&sam)
            .await
            .assert_redirect_to("/famille/langue");

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_visitor_asks_a_manager_to_agree() -> laravel::Result<()> {
    let app = create_committing("test_visits_managers");

    app.scope(async || {
        let Family { ann, sam, space } = family(&app).await?;
        let _mail = mail::fake();
        let member = memberships::members(&space).await?[0].id;
        let path = format!("/famille/membres/{member}");
        let ask = async || {
            app.post(format!("{path}/demande"))
                .acting_as(&ann)
                .form([("change", "member")])
                .await
                .assert_redirect_to("/famille/membres");
            manager_requests::waiting(&space).await
        };
        enter(&app, &ann, &space).await;

        // Not at once, nor the last manager...
        app.delete(&path).acting_as(&ann).await;
        assert_eq!(memberships::role(&sam, &space).await?, Some(Role::Manager));
        assert!(ask().await?.is_empty());

        let kim = User::factory().create().await?;
        memberships::add(&kim, &space, Role::Manager).await?;
        // In a closed space, Sam couldn't answer...
        spaces::close(&ann, &space).await?;
        assert!(ask().await?.is_empty());
        spaces::reopen(&ann, &space).await?;
        assert_eq!(ask().await?.len(), 1);

        // The visitor can cancel it, even in another visit...
        app.delete(visit_of(&space)).acting_as(&ann).await;
        enter(&app, &ann, &space).await;
        app.delete(format!("{path}/demande")).acting_as(&ann).await;
        let request = ask().await?.remove(0);
        // It outlives the visit...
        app.delete(visit_of(&space)).acting_as(&ann).await;
        let accepted = manager_requests::accept(&sam, &space, request.id).await?;

        assert!(matches!(accepted, Ok(ManagerChange::Member)));
        assert_eq!(memberships::role(&sam, &space).await?, Some(Role::Member));
        let marked: Vec<_> = entries(&space)
            .await?
            .into_iter()
            .filter(|(.., during_visit)| *during_visit)
            .map(|(_, action, _)| action)
            .collect();
        assert_eq!(
            marked,
            [
                "manager_request.sent",
                "manager_request.cancelled",
                "manager_request.sent"
            ]
        );

        // A request doesn't outlive the right of the superadmin who made it...
        let lee = User::factory().superadmin().create().await?;
        memberships::add(&lee, &space, Role::Manager).await?;
        enter(&app, &ann, &space).await;
        let member = memberships::members(&space)
            .await?
            .into_iter()
            .find(|member| member.user_id == kim.id)
            .unwrap();
        app.post(format!("/famille/membres/{}/demande", member.id))
            .acting_as(&ann)
            .form([("change", "removal")])
            .await;
        assert_eq!(manager_requests::waiting(&space).await?.len(), 1);
        superadmins::revoke(&ann.email).await?;
        assert!(manager_requests::waiting(&space).await?.is_empty());
        assert_eq!(entries(&space).await?.pop().unwrap().1, "manager_request.ended");

        Ok(())
    })
    .await
}

#[laravel::test]
async fn an_invitation_of_a_visitor_is_for_someone_else_to_accept() -> laravel::Result<()> {
    let app = create_committing("test_visits_invitation");

    app.scope(async || {
        let Family { ann, space, .. } = family(&app).await?;
        let _mail = mail::fake();
        enter(&app, &ann, &space).await;

        app.post("/famille/membres/invitations")
            .acting_as(&ann)
            .form([("email", "lou@example.com"), ("role", "manager")])
            .await
            .assert_redirect_to("/famille/membres");

        assert_eq!(invitations::waiting(&space).await?.len(), 1);
        assert_eq!(memberships::members(&space).await?.len(), 1);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn every_end_has_a_text_in_both_languages(_app: Application) {
    for language in ["en", "fr"] {
        lang::set_locale(language);
        assert!(title("visit.started").is_some());
        for code in ["departure", "hour", "right", "membership"] {
            let detail = &details(&json!({ "end": code }))[0];
            assert!(detail.label != "end" && detail.value != code, "{code} in {language}");
        }
    }
}

use app::actions::memberships::{self, invitations};
use app::mail::{FromSite, SpaceDeleted, SpaceInvitation, SpaceRestored};
use app::models::{JournalEntry, Role, Space, SpaceState, User};
use app::support::dates;
use app::support::locale::Locale;
use app::support::tokens;
use app::testing::{create_committing, install, journal, rebuild_database};
use laravel::mail;
use laravel::model::create;
use laravel::time::Timestamp;
use tenancy::testing::prelude::*;

async fn member(space: &Space, role: Role) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    memberships::add(&user, space, role).await?;

    Ok(user)
}

fn deletion(space: &Space) -> String {
    format!("/admin/spaces/{}/deletion", space.id)
}

async fn actions(space: &Space) -> laravel::Result<Vec<String>> {
    Ok(journal(space).await?.into_iter().map(|(_, action, _)| action).collect())
}

#[laravel::test]
async fn a_space_is_deleted_by_typing_its_name() -> laravel::Result<()> {
    let app = create_committing("test_deletion_name");

    app.scope(async || {
        rebuild_database(&app).await;
        app.freeze_second();
        let mail = mail::fake();
        let ann = install(Locale::En).await?;
        let family = create!(Space::factory() { name: "Famille", address: "famille" }).await?;
        let sam = member(&family, Role::Manager).await?;
        let lou = member(&family, Role::Member).await?;
        let delete = async |name| app.post(deletion(&family)).acting_as(&ann).form([("name", name)]).await;

        for name in ["", "famille", "Club"] {
            delete(name).await.assert_invalid(&["name"]);
        }
        assert_eq!(Space::find_or_fail(family.id).await?.erase_at, None);
        mail.assert_nothing_sent();

        delete(" Famille ").await.assert_redirect_to("/admin/spaces");
        let erase_at = laravel::now().timestamp() + (30 * 24).hours();
        assert_eq!(Space::find_or_fail(family.id).await?.erase_at, Some(erase_at));
        let date = dates::long(erase_at, Locale::Fr);
        mail.assert_queued_where::<FromSite<SpaceDeleted>>(|queued| {
            queued.has_to(&sam.email)
                && queued.subject() == "Un espace est en suppression"
                && queued
                    .html()
                    .is_some_and(|html| html.contains(&date) && html.contains("Famille"))
        });

        // Deleted twice, by a double click or by two people, it keeps its date...
        app.travel(2.days());
        delete("Famille").await.assert_redirect_to("/admin/spaces");
        assert_eq!(Space::find_or_fail(family.id).await?.erase_at, Some(erase_at));
        mail.assert_queued_times::<FromSite<SpaceDeleted>>(1);
        assert!(!mail.queued::<FromSite<SpaceDeleted>>()[0].has_to(&lou.email));
        assert_eq!(actions(&family).await?, ["space.deleted"]);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_space_without_managers_is_deleted_without_an_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let ann = install(Locale::En).await?;
    let family = create!(Space::factory() { name: "Famille" }).await?;

    app.post(deletion(&family))
        .acting_as(&ann)
        .form([("name", "Famille")])
        .await
        .assert_redirect_to("/admin/spaces");

    assert!(Space::find_or_fail(family.id).await?.is_being_deleted());
    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn a_name_is_typed_as_the_page_shows_it(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let club = create!(Space::factory() { name: "Club  Roy" }).await?;

    app.post(deletion(&club))
        .acting_as(&ann)
        .form([("name", "Club Roy")])
        .await
        .assert_redirect_to("/admin/spaces");

    Ok(())
}

#[laravel::test]
async fn a_space_being_deleted_looks_unknown_to_everyone(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let family = create!(Space::factory().being_deleted() { address: "famille" }).await?;
    let sam = member(&family, Role::Manager).await?;

    for user in [&ann, &sam] {
        let unknown = app.get("/inconnu").acting_as(user).await;
        let deleted = app.get("/famille").acting_as(user).await;
        deleted.assert_not_found();
        assert_eq!(deleted.text().replace("famille", "inconnu"), unknown.text());
    }

    Ok(())
}

#[laravel::test]
async fn a_space_being_deleted_keeps_its_address_and_refuses_changes(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let family = create!(Space::factory().being_deleted() { name: "Famille", address: "famille" }).await?;
    let page = format!("/admin/spaces/{}", family.id);
    let form = |address| {
        [
            ("name", "Tribu"),
            ("address", address),
            ("language", "en"),
            ("manager_email", "lou@example.com"),
        ]
    };

    app.post("/admin/spaces")
        .acting_as(&ann)
        .form(form("famille"))
        .await
        .assert_invalid_messages(&[("address", "Another space has this address.")]);

    app.put(&page)
        .acting_as(&ann)
        .form(form("tribu"))
        .await
        .assert_not_found();
    app.post(format!("{page}/closure"))
        .acting_as(&ann)
        .await
        .assert_not_found();
    app.delete(format!("{page}/closure"))
        .acting_as(&ann)
        .await
        .assert_not_found();

    let family = Space::find_or_fail(family.id).await?;
    assert_eq!((family.name.as_str(), family.state), ("Famille", SpaceState::Open));

    Ok(())
}

#[laravel::test]
async fn the_invitations_of_a_space_being_deleted_wait_for_its_restoration(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let ann = install(Locale::En).await?;
    let family = create!(Space::factory() { name: "Famille" }).await?;
    let sam = member(&family, Role::Manager).await?;
    let invite = async |email| invitations::invite(&sam, &family, email, Role::Reader).await;
    let invitation = invite("lou@example.com").await?.unwrap();
    let url = mail.queued::<FromSite<SpaceInvitation>>()[0]
        .mailable()
        .email
        .url
        .clone();
    let hash = tokens::hash(url.split_once("token=").unwrap().1);
    let lou = create!(User::factory() { email: "lou@example.com" }).await?;
    app.post(deletion(&family))
        .acting_as(&ann)
        .form([("name", "Famille")])
        .await;

    assert!(invitations::find(&hash).await?.is_none());
    assert!(invitations::accept(&lou, &hash).await?.is_err());
    assert!(invite("kim@example.com").await.is_err());
    // A job that was waiting for its turn...
    invitations::send(invitation.id).await?;
    mail.assert_queued_times::<FromSite<SpaceInvitation>>(1);
    app.post(format!("/admin/spaces/{}/manager", family.id))
        .acting_as(&ann)
        .form([("email", "kim@example.com")])
        .await
        .assert_not_found();

    app.delete(deletion(&family)).acting_as(&ann).await;
    assert!(invitations::accept(&lou, &hash).await?.is_ok());

    Ok(())
}

#[laravel::test]
async fn restoring_gives_everything_back() -> laravel::Result<()> {
    let app = create_committing("test_deletion_restore");

    app.scope(async || {
        rebuild_database(&app).await;
        let mail = mail::fake();
        let ann = install(Locale::En).await?;
        let family = create!(Space::factory() { name: "Famille", address: "famille" }).await?;
        let club = create!(Space::factory().closed() { name: "Club", address: "club" }).await?;

        for (space, page, says) in [
            (&family, "Spaces/Show", "/famille"),
            (&club, "Spaces/Closed", "Il est fermé"),
        ] {
            let sam = member(space, Role::Manager).await?;
            space
                .run(async { create!(JournalEntry { action: "invited" }).await })
                .await?;
            app.post(deletion(space))
                .acting_as(&ann)
                .form([("name", &space.name)])
                .await;

            for _ in 0..2 {
                app.delete(deletion(space))
                    .acting_as(&ann)
                    .await
                    .assert_redirect_to("/admin/spaces");
            }

            app.get(format!("/{}", space.address))
                .acting_as(&sam)
                .await
                .assert_ok()
                .assert_inertia()
                .component(page);
            assert_eq!(actions(space).await?, ["invited", "space.deleted", "space.restored"]);
            mail.assert_queued_where::<FromSite<SpaceRestored>>(|queued| {
                queued.has_to(&sam.email) && queued.html().is_some_and(|html| html.contains(says))
            });
        }
        mail.assert_queued_times::<FromSite<SpaceRestored>>(2);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_space_can_no_longer_be_restored_once_its_date_has_passed(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let ann = install(Locale::En).await?;
    let family = Space::factory().being_deleted().create().await?;
    app.travel(30.days());

    let refused = app.delete(deletion(&family)).acting_as(&ann).await;

    app.get("/admin/spaces")
        .with_cookies_from(&refused)
        .acting_as(&ann)
        .await
        .assert_inertia()
        .flash("toast", "It is too late to restore this space.")
        .equals("spaces.0.canRestore", false);
    assert!(Space::find_or_fail(family.id).await?.is_being_deleted());
    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn the_administration_shows_when_a_space_will_be_erased(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::Fr).await?;
    app.travel_to("2027-01-02T03:00:00Z".parse::<Timestamp>()?);
    let family = Space::factory().being_deleted().create().await?;

    app.get("/admin/espaces")
        .acting_as(&ann)
        .await
        .assert_inertia()
        .equals("spaces.0.eraseOn", "1er février 2027")
        .equals("spaces.0.canRestore", true)
        .equals(
            "spaces.0.links.deletion",
            format!("/admin/espaces/{}/suppression", family.id),
        );

    Ok(())
}

#[test]
fn a_date_is_written_in_the_language() {
    let date = |text: &str, language| dates::long(text.parse().unwrap(), language);

    assert_eq!(date("2027-01-30T23:59:59Z", Locale::En), "January 30, 2027");
    assert_eq!(date("2027-08-30T00:00:00Z", Locale::Fr), "30 août 2027");
    assert_eq!(date("2027-02-01T00:00:00Z", Locale::Fr), "1er février 2027");
}

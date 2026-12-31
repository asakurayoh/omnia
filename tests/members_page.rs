use app::actions::memberships::{self, invitations};
use app::models::{Invitation, Membership, Role, Space, User};
use app::support::locale::Locale;
use app::testing::{install, routes};
use laravel::http::Method;
use laravel::mail;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

/// A space in English at `/family`, with its manager, Sam, its member, Lou, and an invitation to Kim.
struct Family {
    space: Space,
    sam: User,
    lou: User,
    membership: Membership,
    invitation: Invitation,
}

async fn family() -> laravel::Result<Family> {
    let _mail = mail::fake();
    let space = create!(Space::factory() { name: "Family", address: "family", language: Locale::En }).await?;
    let sam = create!(User::factory() { name: "Sam", email: "sam@example.com" }).await?;
    let lou = create!(User::factory() { name: "Lou", email: "lou@example.com" }).await?;
    memberships::add(&sam, &space, Role::Manager).await?;
    let membership = memberships::add(&lou, &space, Role::Member).await?;
    let invitation = invitations::invite(&sam, &space, "kim@example.com", Role::Reader)
        .await?
        .unwrap();

    Ok(Family {
        space,
        sam,
        lou,
        membership,
        invitation,
    })
}

/// Check the message that the next page shows.
async fn assert_toast(app: &Application, user: &User, answer: &TestResponse, message: &str) {
    app.get("/family/members")
        .acting_as(user)
        .with_cookies_from(answer)
        .await
        .assert_inertia()
        .flash("toast", message);
}

#[laravel::test]
async fn only_managers_use_the_members_pages(app: Application) -> laravel::Result<()> {
    let superadmin = install(Locale::En).await?;
    let family = family().await?;
    let reader = User::factory().create().await?;
    memberships::add(&reader, &family.space, Role::Reader).await?;
    let stranger = User::factory().create().await?;
    let pages: Vec<_> = routes(&app)
        .await?
        .into_iter()
        .filter(|(_, uri)| uri.contains("/members") || uri.contains("/membres"))
        .map(|(method, uri)| {
            let path = uri
                .replace("{tenant}", "family")
                .replace("{member}", &family.membership.id.to_string())
                .replace("{invitation}", &family.invitation.id.to_string());
            (method, path)
        })
        .collect();
    assert_eq!(pages.len(), 16, "{pages:?}");

    for (method, path) in pages {
        let send = async |user: &User| app.request(method.clone(), &path).acting_as(user).await;
        for user in [&family.lou, &reader] {
            if (&method, path.as_str()) == (&Method::GET, "/family/membres") {
                send(user).await.assert_redirect_to("/family/members");
            } else {
                send(user).await.assert_forbidden();
            }
        }
        for user in [&stranger, &superadmin] {
            send(user).await.assert_not_found();
        }
        if method == Method::GET {
            app.get(&path).await.assert_redirect_to("/login");
        }
    }
    assert_eq!(memberships::members(&family.space).await?.len(), 3);
    assert_eq!(invitations::waiting(&family.space).await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn the_list_shows_only_this_space(app: Application) -> laravel::Result<()> {
    install(Locale::Fr).await?;
    let family = family().await?;
    let club = Space::factory().create().await?;
    memberships::add(&User::factory().create().await?, &club, Role::Reader).await?;
    let _mail = mail::fake();
    invitations::invite(&family.sam, &club, "eve@example.com", Role::Reader)
        .await?
        .unwrap();

    app.get("/family/members")
        .acting_as(&family.sam)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Spaces/Members")
        .satisfies("members", |members: Vec<Value>| {
            let names: Vec<_> = members.iter().map(|member| member["name"].as_str().unwrap()).collect();
            names == ["Lou", "Sam"]
        })
        .equals(
            "members.0",
            json!({
                "id": family.membership.id,
                "name": "Lou",
                "email": "lou@example.com",
                "role": "member",
                "isYou": false,
                "link": format!("/family/members/{}", family.membership.id),
                "ask": null,
            }),
        )
        .satisfies("invitations", |waiting: Vec<Value>| {
            waiting.len() == 1 && waiting[0]["email"] == "kim@example.com" && waiting[0]["expired"] == false
        })
        .equals("currentSpace.role", "manager")
        .equals("currentSpace.links.members", "/family/members")
        .equals("currentSpace.links.leave", "/family/leave");

    Ok(())
}

#[laravel::test]
async fn a_manager_invites_sends_again_and_cancels(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let family = family().await?;
    let _mail = mail::fake();
    let invite = async |email: &str, role: &str| -> TestResponse {
        app.post("/family/members/invitations")
            .acting_as(&family.sam)
            .form([("email", email), ("role", role)])
            .await
    };

    let invited = invite(" Eve@Example.com ", "reader").await;
    invited.assert_redirect_to("/family/members");
    assert_toast(
        &app,
        &family.sam,
        &invited,
        "The invitation was sent to eve@example.com.",
    )
    .await;
    invite("", "king").await.assert_invalid(&["email", "role"]);
    invite("eve", "reader").await.assert_invalid(&["email"]);
    invite("lou@example.com", "reader")
        .await
        .assert_invalid_messages(&[("email", "already a member")]);

    let path = format!("/family/members/invitations/{}", family.invitation.id);
    let again = app.put(&path).acting_as(&family.sam).await;
    again.assert_redirect_to("/family/members");
    assert_toast(&app, &family.sam, &again, "The invitation was sent to kim@example.com.").await;
    // The page may be older than the invitation...
    let gone = app.delete(&path).acting_as(&family.sam).await;
    assert_toast(&app, &family.sam, &gone, "This invitation no longer waits.").await;
    for invitation in invitations::waiting(&family.space).await? {
        app.delete(format!("/family/members/invitations/{}", invitation.id))
            .acting_as(&family.sam)
            .await
            .assert_redirect_to("/family/members");
    }
    assert!(invitations::waiting(&family.space).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_manager_changes_a_role_and_removes_someone_at_once(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let family = family().await?;
    let path = format!("/family/members/{}", family.membership.id);

    app.put(&path)
        .acting_as(&family.sam)
        .form([("role", "king")])
        .await
        .assert_invalid(&["role"]);
    app.put(&path)
        .acting_as(&family.sam)
        .form([("role", "reader")])
        .await
        .assert_redirect_to("/family/members");
    assert_eq!(memberships::role(&family.lou, &family.space).await?, Some(Role::Reader));
    app.get("/family").acting_as(&family.lou).await.assert_ok();

    app.delete(&path)
        .acting_as(&family.sam)
        .await
        .assert_redirect_to("/family/members");
    app.get("/family").acting_as(&family.lou).await.assert_not_found();
    let gone = app.delete(&path).acting_as(&family.sam).await;
    assert_toast(&app, &family.sam, &gone, "This person is no longer a member.").await;

    Ok(())
}

#[laravel::test]
async fn a_manager_cannot_touch_another_manager(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let family = family().await?;
    let kim = User::factory().create().await?;
    let membership = memberships::add(&kim, &family.space, Role::Manager).await?;
    let path = format!("/family/members/{}", membership.id);

    let lowered = app.put(&path).acting_as(&family.sam).form([("role", "reader")]).await;
    let removed = app.delete(&path).acting_as(&family.sam).await;

    for refused in [lowered, removed] {
        assert_toast(
            &app,
            &family.sam,
            &refused,
            "A manager can't be removed or given a lower role without their agreement.",
        )
        .await;
    }
    assert_eq!(memberships::role(&kim, &family.space).await?, Some(Role::Manager));

    Ok(())
}

#[laravel::test]
async fn a_manager_of_one_space_cannot_touch_another(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let family = family().await?;
    let club = create!(Space::factory() { address: "club", language: Locale::En }).await?;
    let kim = User::factory().create().await?;
    memberships::add(&kim, &club, Role::Manager).await?;
    let _mail = mail::fake();
    let member = format!("/club/members/{}", family.membership.id);
    let invitation = format!("/club/members/invitations/{}", family.invitation.id);

    app.put(&member)
        .acting_as(&kim)
        .form([("role", "reader")])
        .await
        .assert_redirect_to("/club/members");
    for request in [app.delete(&member), app.put(&invitation), app.delete(&invitation)] {
        request.acting_as(&kim).await.assert_redirect_to("/club/members");
    }

    assert_eq!(memberships::role(&family.lou, &family.space).await?, Some(Role::Member));
    assert_eq!(invitations::waiting(&family.space).await?[0].id, family.invitation.id);

    Ok(())
}

#[laravel::test]
async fn everyone_can_leave_but_the_last_manager(app: Application) -> laravel::Result<()> {
    install(Locale::Fr).await?;
    let family = family().await?;
    let leave = async |user: &User| app.post("/family/leave").acting_as(user).await;

    app.get("/family/leave")
        .acting_as(&family.lou)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Spaces/Leave")
        .equals("canLeave", true)
        .equals("currentSpace.links.members", Value::Null);
    let left = leave(&family.lou).await;
    left.assert_redirect_to("/");
    app.get("/")
        .acting_as(&family.lou)
        .with_cookies_from(&left)
        .await
        .assert_inertia()
        .flash("toast", "Tu as quitté « Family ».");
    app.get("/family").acting_as(&family.lou).await.assert_not_found();

    app.get("/family/leave")
        .acting_as(&family.sam)
        .await
        .assert_inertia()
        .equals("canLeave", false);
    leave(&family.sam).await.assert_redirect_to("/family/leave");
    assert_eq!(
        memberships::role(&family.sam, &family.space).await?,
        Some(Role::Manager)
    );
    leave(&User::factory().create().await?).await.assert_not_found();

    Ok(())
}

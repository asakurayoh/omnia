//! These tests commit what they write, since the journal of a space has a connection of its own.

use app::actions::memberships::{self, Refused, invitations};
use app::models::{Membership, Role, Space, User};
use app::support::locale::Locale;
use app::testing::{create_committing, install, journal, rebuild_database};
use laravel::mail;
use laravel::model::{create, update};
use laravel::task;
use laravel::testing::prelude::*;

/// A space with its manager, Sam.
async fn family(app: &Application) -> laravel::Result<(Space, User)> {
    rebuild_database(app).await;
    install(Locale::En).await?;
    let family = Space::factory().create().await?;
    let sam = create!(User::factory() { name: "Sam", email: "sam@example.com" }).await?;
    memberships::add(&sam, &family, Role::Manager).await?;

    Ok((family, sam))
}

async fn lou(space: &Space, role: Role) -> laravel::Result<(User, Membership)> {
    let lou = create!(User::factory() { name: "Lou", email: "lou@example.com" }).await?;
    let membership = memberships::add(&lou, space, role).await?;

    Ok((lou, membership))
}

#[laravel::test]
async fn a_manager_changes_the_role_of_a_reader() -> laravel::Result<()> {
    let app = create_committing("test_members_role");

    app.scope(async || {
        let (family, sam) = family(&app).await?;
        let (lou, membership) = lou(&family, Role::Reader).await?;

        for _ in 0..2 {
            let changed = memberships::change_role(&sam, &family, membership.id, Role::Member).await?;
            assert_eq!(changed, Ok(()));
        }
        assert_eq!(memberships::role(&lou, &family).await?, Some(Role::Member));
        memberships::change_role(&sam, &family, membership.id, Role::Manager)
            .await?
            .unwrap();
        assert_eq!(memberships::role(&lou, &family).await?, Some(Role::Manager));

        let change = |from: &str, to: &str| {
            (
                Some("Sam".to_owned()),
                "member.role_changed".to_owned(),
                json!({ "name": "Lou", "email": "lou@example.com", "role": { "from": from, "to": to } }),
            )
        };
        assert_eq!(
            journal(&family).await?,
            [change("reader", "member"), change("member", "manager")]
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_manager_removes_a_member() -> laravel::Result<()> {
    let app = create_committing("test_members_removal");

    app.scope(async || {
        let (family, sam) = family(&app).await?;
        let (mut lou, membership) = lou(&family, Role::Member).await?;
        // An invitation sent before the member took this address must not let them come back...
        let _mail = mail::fake();
        invitations::invite(&sam, &family, "lou.new@example.com", Role::Reader)
            .await?
            .unwrap();
        update!(lou {
            email: "lou.new@example.com"
        })
        .await?;

        assert_eq!(memberships::remove(&sam, &family, membership.id).await?, Ok(()));

        assert_eq!(memberships::role(&lou, &family).await?, None);
        assert!(invitations::waiting(&family).await?.is_empty());
        assert_eq!(
            journal(&family).await?[1..],
            [
                (
                    Some("Sam".to_owned()),
                    "member.removed".to_owned(),
                    json!({ "name": "Lou", "email": "lou.new@example.com", "role": "member" })
                ),
                (
                    Some("Sam".to_owned()),
                    "invitation.cancelled".to_owned(),
                    json!({ "email": "lou.new@example.com", "role": "reader" })
                ),
            ]
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_manager_can_be_neither_lowered_nor_removed() -> laravel::Result<()> {
    let app = create_committing("test_members_manager");

    app.scope(async || {
        let (family, sam) = family(&app).await?;
        let (lou, membership) = lou(&family, Role::Manager).await?;

        let lowered = memberships::change_role(&sam, &family, membership.id, Role::Reader).await?;
        let removed = memberships::remove(&sam, &family, membership.id).await?;

        assert_eq!((lowered, removed), (Err(Refused::Manager), Err(Refused::Manager)));
        assert_eq!(memberships::role(&lou, &family).await?, Some(Role::Manager));
        assert!(journal(&family).await?.is_empty());

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_membership_of_another_space_is_not_found() -> laravel::Result<()> {
    let app = create_committing("test_members_other_space");

    app.scope(async || {
        let (family, sam) = family(&app).await?;
        let club = Space::factory().create().await?;
        let (lou, membership) = lou(&club, Role::Reader).await?;

        let changed = memberships::change_role(&sam, &family, membership.id, Role::Member).await?;
        let removed = memberships::remove(&sam, &family, membership.id).await?;
        assert_eq!((changed, removed), (Err(Refused::Gone), Err(Refused::Gone)));

        assert_eq!(memberships::role(&lou, &club).await?, Some(Role::Reader));
        let names: Vec<_> = memberships::members(&family)
            .await?
            .iter()
            .map(|member| member.user.name.clone())
            .collect();
        assert_eq!(names, ["Sam"]);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_members_are_sorted_as_in_a_dictionary() -> laravel::Result<()> {
    let app = create_committing("test_members_order");

    app.scope(async || {
        let (family, _) = family(&app).await?;
        for name in ["Zoé", "Élise", "eve"] {
            let user = create!(User::factory() { name: name }).await?;
            memberships::add(&user, &family, Role::Manager).await?;
        }

        let members = memberships::members(&family).await?;
        let names: Vec<_> = members.iter().map(|member| member.user.name.as_str()).collect();
        assert_eq!(names, ["Élise", "eve", "Sam", "Zoé"]);
        let overviews = memberships::overviews(&[family]).await?;
        assert_eq!(overviews[0].managers, names);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn everyone_can_leave_but_the_last_manager() -> laravel::Result<()> {
    let app = create_committing("test_members_leaving");

    app.scope(async || {
        let (family, sam) = family(&app).await?;
        let (lou, _) = lou(&family, Role::Reader).await?;

        assert!(!memberships::can_leave(&sam, &family).await?);
        assert_eq!(memberships::leave(&sam, &family).await?, Err(Refused::LastManager));
        assert!(memberships::can_leave(&lou, &family).await?);
        assert_eq!(memberships::leave(&lou, &family).await?, Ok(()));

        assert_eq!(memberships::role(&sam, &family).await?, Some(Role::Manager));
        assert_eq!(memberships::role(&lou, &family).await?, None);
        assert_eq!(
            journal(&family).await?,
            [(
                Some("Lou".to_owned()),
                "member.left".to_owned(),
                json!({ "role": "reader" })
            )]
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn two_managers_who_leave_at_the_same_time_leave_one() -> laravel::Result<()> {
    let app = create_committing("test_members_race");

    app.scope(async || {
        let (family, sam) = family(&app).await?;
        let (lou, _) = lou(&family, Role::Manager).await?;

        let left = task::map([sam, lou], 2, async |manager| {
            memberships::leave(&manager, &family).await
        })
        .await?;

        assert_eq!(left.iter().filter(|left| left.is_ok()).count(), 1);
        assert_eq!(memberships::members(&family).await?.len(), 1);

        Ok(())
    })
    .await
}

use app::actions::memberships;
use app::actions::memberships::invitations::{self, NotAccepted, Refused};
use app::mail::{FirstManagerInvitation, FromSite, SpaceInvitation};
use app::models::{Invitation, Membership, Role, Space, SpaceState, User};
use app::support::locale::Locale;
use app::support::tokens;
use app::testing::{create_committing, install, journal, rebuild_database};
use laravel::mail::{self, MailFake};
use laravel::model::{create, update};
use laravel::task;
use laravel::testing::prelude::*;

const LOU: &str = "lou@example.com";

/// A space at `/famille`, in French, with its manager, Sam.
async fn family() -> laravel::Result<(Space, User)> {
    install(Locale::En).await?;
    let family = create!(Space::factory() { name: "Famille", address: "famille" }).await?;
    let sam = create!(User::factory() { name: "Sam", email: "sam@example.com" }).await?;
    memberships::add(&sam, &family, Role::Manager).await?;

    Ok((family, sam))
}

async fn invite(by: &User, space: &Space, email: &str) -> laravel::Result<Invitation> {
    Ok(invitations::invite(by, space, email, Role::Member).await?.unwrap())
}

/// The hash of the token in the latest invitation sent.
fn latest_hash(mail: &MailFake) -> String {
    let sent = mail.queued::<FromSite<SpaceInvitation>>();
    let url = &sent.last().expect("an invitation").mailable().email.url;

    tokens::hash(url.split_once("/invitation?token=").expect("a link with a token").1)
}

async fn works(hash: &str) -> laravel::Result<bool> {
    Ok(invitations::find(hash).await?.is_some())
}

#[laravel::test]
async fn the_email_names_the_space_the_inviter_and_the_role(_app: Application) -> laravel::Result<()> {
    let (mut family, sam) = family().await?;
    let mail = mail::fake();

    invite(&sam, &family, LOU).await?;
    mail.assert_queued_where::<FromSite<SpaceInvitation>>(|sent| {
        let text = sent.text().unwrap_or_default();
        sent.has_to(LOU)
            && sent.subject() == "Rejoins « Famille » sur Omnia"
            && ["Sam", "Famille", "membre", "/famille", "/invitation?token=", "7 jours"]
                .iter()
                .all(|expected| text.contains(expected))
    });

    update!(family { language: Locale::En }).await?;
    invitations::invite(&sam, &family, "kim@example.com", Role::Reader)
        .await?
        .unwrap();
    mail.assert_queued_where::<FromSite<SpaceInvitation>>(|sent| {
        sent.has_to("kim@example.com")
            && sent.subject() == "Join “Famille” on Omnia"
            && sent.text().is_some_and(|text| text.contains("reader"))
    });

    Ok(())
}

#[laravel::test]
async fn only_the_hash_of_the_token_is_stored(_app: Application) -> laravel::Result<()> {
    let (family, sam) = family().await?;
    let mail = mail::fake();

    let id = invite(&sam, &family, LOU).await?.id;

    let stored = Invitation::find_or_fail(id).await?.token_hash;
    assert_eq!(stored, Some(latest_hash(&mail)));

    Ok(())
}

#[laravel::test]
async fn sending_again_replaces_the_link(_app: Application) -> laravel::Result<()> {
    let (family, sam) = family().await?;
    let mail = mail::fake();
    let first = invite(&sam, &family, LOU).await?;
    let old = latest_hash(&mail);
    assert!(works(&old).await?);

    let second = invitations::send_again(&sam, &family, first.id).await?.unwrap();

    assert!(!works(&old).await? && works(&latest_hash(&mail)).await?);
    assert_eq!((second.email.as_str(), second.role), (LOU, Role::Member));
    assert_eq!(invitations::waiting(&family).await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn inviting_the_same_address_replaces_the_invitation(_app: Application) -> laravel::Result<()> {
    let (family, sam) = family().await?;
    let mail = mail::fake();
    invite(&sam, &family, LOU).await?;
    let old = latest_hash(&mail);

    invitations::invite(&sam, &family, "Lou@Example.com", Role::Reader)
        .await?
        .unwrap();

    let waiting = invitations::waiting(&family).await?;
    assert_eq!(waiting.len(), 1);
    assert_eq!((waiting[0].email.as_str(), waiting[0].role), (LOU, Role::Reader));
    assert!(!works(&old).await?);

    Ok(())
}

#[laravel::test]
async fn a_member_cannot_be_invited(_app: Application) -> laravel::Result<()> {
    let (family, sam) = family().await?;
    let mail = mail::fake();

    let refused = invitations::invite(&sam, &family, "Sam@example.com", Role::Reader).await?;

    assert!(matches!(refused, Err(Refused::AlreadyMember)));
    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn the_sixth_sending_to_an_address_waits(app: Application) -> laravel::Result<()> {
    let (family, sam) = family().await?;
    let club = Space::factory().create().await?;
    let _mail = mail::fake();
    app.freeze_time();
    for _ in 0..5 {
        invite(&sam, &family, LOU).await?;
    }

    let refused = invitations::invite(&sam, &family, LOU, Role::Member).await?;
    assert!(matches!(refused, Err(Refused::TooSoon(_))));
    let id = invitations::waiting(&family).await?[0].id;
    let refused = invitations::send_again(&sam, &family, id).await?;
    assert!(matches!(refused, Err(Refused::TooSoon(_))));

    // The answer must not tell what another space does...
    invite(&sam, &club, LOU).await?;
    invite(&sam, &family, "kim@example.com").await?;
    app.travel(61.minutes());
    invite(&sam, &family, LOU).await?;

    Ok(())
}

#[laravel::test]
async fn the_thirty_first_sending_of_a_space_waits(app: Application) -> laravel::Result<()> {
    let (family, sam) = family().await?;
    let _mail = mail::fake();
    app.freeze_time();
    for number in 0..30 {
        invite(&sam, &family, &format!("person{number}@example.com")).await?;
    }

    let refused = invitations::invite(&sam, &family, LOU, Role::Member).await?;
    assert!(matches!(refused, Err(Refused::TooSoon(_))));

    Ok(())
}

#[laravel::test]
async fn a_closed_space_sends_nothing(_app: Application) -> laravel::Result<()> {
    let (mut family, sam) = family().await?;
    let mail = mail::fake();
    let id = invite(&sam, &family, LOU).await?.id;
    update!(family {
        state: SpaceState::Closed
    })
    .await?;

    let invited = invitations::invite(&sam, &family, "kim@example.com", Role::Member).await?;
    let sent_again = invitations::send_again(&sam, &family, id).await?;
    // A job that was waiting for its turn...
    invitations::send(id).await?;

    assert!(matches!(
        (invited, sent_again),
        (Err(Refused::SpaceClosed), Err(Refused::SpaceClosed))
    ));
    mail.assert_queued_times::<FromSite<SpaceInvitation>>(1);

    Ok(())
}

#[laravel::test]
async fn a_link_works_for_seven_days(app: Application) -> laravel::Result<()> {
    let (family, sam) = family().await?;
    let mail = mail::fake();
    app.freeze_time();
    invite(&sam, &family, LOU).await?;
    let hash = latest_hash(&mail);

    app.travel((7 * 24 - 1).hours());
    assert!(works(&hash).await?);
    app.travel(1.hours());
    assert!(!works(&hash).await?);
    let waiting = invitations::waiting(&family).await?;
    assert!(waiting.len() == 1 && waiting[0].is_expired());

    Ok(())
}

#[laravel::test]
async fn a_cancelled_link_no_longer_works(_app: Application) -> laravel::Result<()> {
    let (family, sam) = family().await?;
    let mail = mail::fake();
    let id = invite(&sam, &family, LOU).await?.id;

    invitations::cancel(&sam, &family, id).await?.unwrap();

    assert!(!works(&latest_hash(&mail)).await?);
    assert!(invitations::waiting(&family).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn the_first_manager_replaces_the_one_who_waited(_app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let family = create!(Space::factory() { name: "Famille" }).await?;
    let mail = mail::fake();

    for email in ["wrong@example.com", LOU] {
        invitations::invite_first_manager(&ann, &family, email).await?.unwrap();
    }

    let waiting = invitations::waiting(&family).await?;
    assert_eq!(waiting.len(), 1);
    assert_eq!((waiting[0].email.as_str(), waiting[0].role), (LOU, Role::Manager));
    mail.assert_queued_times::<FromSite<FirstManagerInvitation>>(2);
    mail.assert_queued_where::<FromSite<FirstManagerInvitation>>(|sent| {
        sent.has_to(LOU) && sent.text().is_some_and(|text| text.contains("responsable"))
    });

    Ok(())
}

#[laravel::test]
async fn nobody_names_a_first_manager_once_there_is_one(_app: Application) -> laravel::Result<()> {
    let (family, _) = family().await?;
    let ann = User::factory().superadmin().create().await?;
    let mail = mail::fake();

    let refused = invitations::invite_first_manager(&ann, &family, LOU).await?;

    assert!(matches!(refused, Err(Refused::HasManager)));
    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn someone_already_member_keeps_their_role(_app: Application) -> laravel::Result<()> {
    let (family, sam) = family().await?;
    let mail = mail::fake();
    invite(&sam, &family, LOU).await?;
    let hash = latest_hash(&mail);
    // A manager who takes the invited address...
    let mut sam = User::find_or_fail(sam.id).await?;
    update!(sam { email: LOU }).await?;

    assert!(invitations::accept(&sam, &hash).await?.is_ok());

    assert_eq!(memberships::role(&sam, &family).await?, Some(Role::Manager));
    assert!(!works(&hash).await?);

    Ok(())
}

#[laravel::test]
async fn an_invitation_belongs_to_its_address(_app: Application) -> laravel::Result<()> {
    let (family, sam) = family().await?;
    let mail = mail::fake();
    invite(&sam, &family, LOU).await?;
    let hash = latest_hash(&mail);
    let kim = User::factory().create().await?;

    assert_eq!(
        invitations::accept(&kim, &hash).await?.err(),
        Some(NotAccepted::Invalid)
    );
    assert_eq!(memberships::role(&kim, &family).await?, None);
    assert!(works(&hash).await?);

    Ok(())
}

#[laravel::test]
async fn an_invitation_of_another_space_is_not_found(_app: Application) -> laravel::Result<()> {
    let (family, sam) = family().await?;
    let club = Space::factory().create().await?;
    let mail = mail::fake();
    let id = invite(&sam, &club, LOU).await?.id;

    let sent_again = invitations::send_again(&sam, &family, id).await?;
    let cancelled = invitations::cancel(&sam, &family, id).await?;
    assert!(matches!(
        (sent_again, cancelled),
        (Err(Refused::Gone), Err(Refused::Gone))
    ));

    assert!(works(&latest_hash(&mail)).await?);
    assert!(invitations::waiting(&family).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn accepting_twice_at_the_same_time_joins_once() -> laravel::Result<()> {
    let app = create_committing("test_invitations_race");

    app.scope(async || {
        rebuild_database(&app).await;
        let (family, sam) = family().await?;
        let mail = mail::fake();
        invite(&sam, &family, LOU).await?;
        let hash = latest_hash(&mail);

        let accepted = task::map([1, 2, 3], 3, async |_| {
            invitations::accept_as_new("Lou", &hash)
                .await
                .map(|accepted| accepted.is_ok())
        })
        .await?;

        assert_eq!(accepted.into_iter().filter(|joined| *joined).count(), 1);
        assert_eq!(Membership::query().count().await?, 2);
        assert_eq!(
            journal(&family).await?,
            [
                (
                    Some("Sam".to_owned()),
                    "invitation.sent".to_owned(),
                    json!({ "email": LOU, "role": "member" })
                ),
                (
                    Some("Lou".to_owned()),
                    "member.joined".to_owned(),
                    json!({ "email": LOU, "role": "member" })
                ),
            ]
        );

        Ok(())
    })
    .await
}

use app::actions::email_changes::{self, Confirmation};
use app::actions::{sessions, setup, sign_in};
use app::jobs::{SendEmailChange, SendUndoLink};
use app::mail::{
    ConfirmNewAddress, EmailAddressChanged, EmailAddressTaken, EmailChangeRequested, EmailChangeUndone, FromSite,
};
use app::models::{EmailChange, SignInRequest, User};
use app::support::locale::Locale;
use app::testing::{create_committing, install, rebuild_database};
use laravel::mail::{self, MailFake};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::{queue, task};

const OLD: &str = "ann@example.com";
const NEW: &str = "ann.roy@example.com";

async fn ann(language: Locale) -> laravel::Result<User> {
    install(language).await?;

    create!(User::factory() { name: "Ann", email: OLD }).await
}

async fn ask(app: &Application, user: &User, email: &str) -> TestResponse {
    // `acting_as` keeps the address that the account had...
    let user = User::find_or_fail(user.id).await.unwrap();

    app.post("/profile/email")
        .acting_as(&user)
        .form([("email", email)])
        .await
}

fn token_of(url: &str) -> String {
    url.split_once("?token=").expect("a link with a token").1.to_owned()
}

fn confirm_token(mail: &MailFake) -> String {
    token_of(
        &mail
            .queued::<FromSite<ConfirmNewAddress>>()
            .last()
            .expect("a link")
            .mailable()
            .email
            .url,
    )
}

fn undo_token(mail: &MailFake) -> String {
    token_of(
        &mail
            .queued::<FromSite<EmailAddressChanged>>()
            .last()
            .expect("a link")
            .mailable()
            .email
            .undo_url,
    )
}

/// Press the button of a link, and return what it did: `changed`, `restored` or nothing.
async fn press(app: &Application, address: &str, token: &str) -> Option<String> {
    let answer = app.post(address).form([("token", token)]).await;
    answer.assert_redirect_to(address);
    let page = app.get(address).with_cookies_from(&answer).await;
    page.assert_ok();
    let page = page.assert_inertia();
    page.component("Profile/EmailLinkResult");

    page.prop("result")
        .and_then(|result| result.as_str())
        .map(str::to_owned)
}

async fn confirm(app: &Application, token: &str) -> Option<String> {
    press(app, "/profile/email/confirm", token).await
}

async fn undo(app: &Application, token: &str) -> Option<String> {
    press(app, "/profile/email/undo", token).await
}

async fn change(app: &Application, mail: &MailFake, user: &User, email: &str) -> laravel::Result<()> {
    ask(app, user, email).await.assert_redirect_to("/profile");
    assert_eq!(confirm(app, &confirm_token(mail)).await.as_deref(), Some("changed"));
    assert_eq!(email_of(user).await?, email);

    Ok(())
}

async fn email_of(user: &User) -> laravel::Result<String> {
    Ok(User::find_or_fail(user.id).await?.email)
}

#[laravel::test]
async fn both_addresses_are_told_and_nothing_changes_yet(app: Application) -> laravel::Result<()> {
    let ann = ann(Locale::Fr).await?;
    let mail = mail::fake();

    app.post("/profil/courriel")
        .acting_as(&ann)
        .form([("email", " Ann.Roy@Example.com ")])
        .await
        .assert_redirect_to("/profil");

    mail.assert_queued_where::<FromSite<ConfirmNewAddress>>(|sent| {
        sent.has_to(NEW)
            && sent.subject() == "Confirme ta nouvelle adresse"
            && sent.mailable().email.url.contains("/profil/courriel/confirmer?token=")
    });
    mail.assert_queued_where::<FromSite<EmailChangeRequested>>(|sent| {
        sent.has_to(OLD)
            && sent
                .text()
                .is_some_and(|text| text.contains(NEW) && text.contains("/profil"))
    });
    assert_eq!(email_of(&ann).await?, OLD);
    app.get("/profil")
        .acting_as(&ann)
        .await
        .assert_inertia()
        .equals("pending_email", NEW);

    Ok(())
}

#[laravel::test]
async fn opening_a_link_changes_nothing(app: Application) -> laravel::Result<()> {
    let ann = ann(Locale::En).await?;
    let mail = mail::fake();
    ask(&app, &ann, NEW).await;
    let token = confirm_token(&mail);

    app.get(format!("/profile/email/confirm?token={token}"))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Profile/EmailLink")
        .equals("email", NEW)
        .equals("name", "Ann");
    assert_eq!(email_of(&ann).await?, OLD);

    assert_eq!(confirm(&app, &token).await.as_deref(), Some("changed"));
    app.get(format!("/profile/email/undo?token={}", undo_token(&mail)))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Profile/EmailLink")
        .equals("email", OLD);
    assert_eq!(email_of(&ann).await?, NEW);

    Ok(())
}

#[laravel::test]
async fn a_link_in_the_other_language_keeps_its_token(app: Application) -> laravel::Result<()> {
    install(Locale::Fr).await?;

    app.get("/profile/email/undo?token=abc")
        .await
        .assert_redirect_contains("/profil/courriel/annuler?token=abc");

    Ok(())
}

#[laravel::test]
async fn confirming_changes_the_address_and_tells_the_old_one(app: Application) -> laravel::Result<()> {
    let ann = ann(Locale::En).await?;
    let mail = mail::fake();
    let waiting = sign_in::request(OLD, "192.0.2.1", false).await?.unwrap();

    change(&app, &mail, &ann, NEW).await?;

    mail.assert_queued_where::<FromSite<EmailAddressChanged>>(|sent| {
        sent.has_to(OLD)
            && sent.subject() == "Your address was changed"
            && sent.mailable().email.new_email == NEW
            && sent.mailable().email.undo_url.contains("/profile/email/undo?token=")
    });
    // The database doesn't have the tokens themselves...
    let change = EmailChange::query().first_or_fail().await?;
    assert_ne!(change.confirm_token_hash, Some(confirm_token(&mail)));
    assert_ne!(change.undo_token_hash, Some(undo_token(&mail)));
    assert!(!SignInRequest::find_or_fail(waiting.id).await?.is_open());

    Ok(())
}

#[laravel::test]
async fn a_link_works_for_24_hours_and_once(app: Application) -> laravel::Result<()> {
    let ann = ann(Locale::En).await?;
    let mail = mail::fake();
    ask(&app, &ann, NEW).await;
    let expired = confirm_token(&mail);

    app.travel(24.hours());
    app.get(format!("/profile/email/confirm?token={expired}"))
        .await
        .assert_inertia()
        .component("Profile/EmailLinkResult")
        .equals("result", json!(null));
    assert_eq!(confirm(&app, &expired).await, None);
    app.get("/profile")
        .acting_as(&ann)
        .await
        .assert_inertia()
        .equals("pending_email", json!(null));

    ask(&app, &ann, NEW).await;
    let token = confirm_token(&mail);
    app.travel(86_399.seconds());
    assert_eq!(confirm(&app, &token).await.as_deref(), Some("changed"));
    assert_eq!(confirm(&app, &token).await, None);
    assert_eq!(confirm(&app, "").await, None);

    Ok(())
}

#[laravel::test]
async fn a_new_request_replaces_the_one_that_waits(app: Application) -> laravel::Result<()> {
    let ann = ann(Locale::En).await?;
    let mail = mail::fake();
    ask(&app, &ann, "first@example.com").await;
    let first = confirm_token(&mail);
    ask(&app, &ann, NEW).await;

    assert_eq!(confirm(&app, &first).await, None);
    assert_eq!(email_of(&ann).await?, OLD);
    assert_eq!(confirm(&app, &confirm_token(&mail)).await.as_deref(), Some("changed"));
    assert_eq!(email_of(&ann).await?, NEW);

    Ok(())
}

#[laravel::test]
async fn a_request_can_be_cancelled(app: Application) -> laravel::Result<()> {
    let ann = ann(Locale::En).await?;
    let mail = mail::fake();
    ask(&app, &ann, NEW).await;

    app.delete("/profile/email")
        .acting_as(&ann)
        .await
        .assert_redirect_to("/profile");

    assert_eq!(confirm(&app, &confirm_token(&mail)).await, None);
    assert_eq!(email_of(&ann).await?, OLD);

    Ok(())
}

#[laravel::test]
async fn an_account_asks_five_times_an_hour(app: Application) -> laravel::Result<()> {
    let ann = ann(Locale::En).await?;
    let _mail = mail::fake();
    for _ in 0..5 {
        ask(&app, &ann, NEW).await.assert_redirect_to("/profile");
    }

    ask(&app, &ann, NEW)
        .await
        .assert_invalid_messages(&[("email", "in 60 minutes")]);

    app.travel(1.hours());
    ask(&app, &ann, NEW).await.assert_redirect_to("/profile");

    Ok(())
}

#[laravel::test]
async fn an_invalid_address_or_their_own_is_refused(app: Application) -> laravel::Result<()> {
    let ann = ann(Locale::En).await?;

    for email in ["", "ann@", "ANN@example.com"] {
        ask(&app, &ann, email).await.assert_invalid(&["email"]);
    }

    Ok(())
}

#[laravel::test]
async fn an_address_with_an_account_gets_the_same_answer(app: Application) -> laravel::Result<()> {
    let ann = ann(Locale::En).await?;
    create!(User::factory() { email: "sam@example.com" }).await?;
    let mail = mail::fake();
    let queue = queue::fake();
    for email in ["sam@example.com", NEW] {
        ask(&app, &ann, email).await.assert_redirect_to("/profile");
        app.get("/profile")
            .acting_as(&ann)
            .await
            .assert_inertia()
            .equals("pending_email", email);
    }
    // Only the job knows the difference...
    queue.assert_pushed_times::<SendEmailChange>(2);
    mail.assert_nothing_sent();
    drop(queue);

    ask(&app, &ann, "sam@example.com").await;
    mail.assert_queued_to::<FromSite<EmailAddressTaken>>("sam@example.com");
    mail.assert_queued_to::<FromSite<EmailChangeRequested>>(OLD);
    mail.assert_not_sent::<ConfirmNewAddress>();

    Ok(())
}

#[laravel::test]
async fn an_address_taken_meanwhile_is_not_taken_twice(app: Application) -> laravel::Result<()> {
    let ann = ann(Locale::En).await?;
    let mail = mail::fake();
    ask(&app, &ann, NEW).await;
    create!(User::factory() { email: NEW }).await?;

    assert_eq!(confirm(&app, &confirm_token(&mail)).await, None);
    assert_eq!(email_of(&ann).await?, OLD);

    Ok(())
}

#[laravel::test]
async fn undoing_gives_the_old_address_back(app: Application) -> laravel::Result<()> {
    let ann = ann(Locale::En).await?;
    let mail = mail::fake();
    change(&app, &mail, &ann, NEW).await?;
    let waiting = sign_in::request(NEW, "192.0.2.1", false).await?.unwrap();
    // A request made since then must not work either...
    ask(&app, &ann, "third@example.com").await;
    let third = confirm_token(&mail);
    let token = undo_token(&mail);
    let before = User::find_or_fail(ann.id).await?;

    app.travel(259_199.seconds());
    assert_eq!(undo(&app, &token).await.as_deref(), Some("restored"));

    let after = User::find_or_fail(ann.id).await?;
    assert_eq!(after.email, OLD);
    assert!(User::find_by_email(NEW).await?.is_none());
    assert_ne!(
        after.remember_token.map(|token| token.as_str().to_owned()),
        before.remember_token.map(|token| token.as_str().to_owned())
    );
    assert!(SignInRequest::find_or_fail(waiting.id).await?.closed_at.is_some());
    assert_eq!(confirm(&app, &third).await, None);
    assert_eq!(undo(&app, &token).await, None);

    Ok(())
}

#[laravel::test]
async fn undoing_the_first_change_undoes_the_later_ones(app: Application) -> laravel::Result<()> {
    let ann = ann(Locale::En).await?;
    let mail = mail::fake();
    change(&app, &mail, &ann, NEW).await?;
    let first = undo_token(&mail);
    app.travel(1.minutes());
    change(&app, &mail, &ann, "third@example.com").await?;
    let second = undo_token(&mail);

    assert_eq!(undo(&app, &first).await.as_deref(), Some("restored"));
    assert_eq!(email_of(&ann).await?, OLD);
    assert_eq!(undo(&app, &second).await, None);
    assert_eq!(email_of(&ann).await?, OLD);

    Ok(())
}

#[laravel::test]
async fn undoing_works_for_3_days(app: Application) -> laravel::Result<()> {
    let ann = ann(Locale::En).await?;
    let mail = mail::fake();
    change(&app, &mail, &ann, NEW).await?;

    app.travel(3.days());

    assert_eq!(undo(&app, &undo_token(&mail)).await, None);
    assert_eq!(email_of(&ann).await?, NEW);

    Ok(())
}

#[laravel::test]
async fn the_old_address_stays_reserved_for_3_days(app: Application) -> laravel::Result<()> {
    let ann = ann(Locale::En).await?;
    let sam = create!(User::factory() { email: "sam@example.com" }).await?;
    let mail = mail::fake();
    change(&app, &mail, &ann, NEW).await?;

    assert!(create!(User::factory() { email: OLD }).await.is_err());
    ask(&app, &sam, OLD).await.assert_redirect_to("/profile");
    mail.assert_queued_to::<FromSite<EmailAddressTaken>>(OLD);
    app.travel(3.days());
    create!(User::factory() { email: OLD }).await?;

    Ok(())
}

#[laravel::test]
async fn the_setup_cannot_take_a_reserved_address(app: Application) -> laravel::Result<()> {
    let ann = ann(Locale::En).await?;
    let mail = mail::fake();
    change(&app, &mail, &ann, NEW).await?;
    laravel::model::update!(app::models::Installation::query() { installed_at: None }).await?;

    let token = setup::token(false).await?;

    assert!(setup::install(&token, Locale::En, "Sam", OLD).await.is_err());

    Ok(())
}

#[laravel::test]
async fn two_accounts_never_get_the_same_address() -> laravel::Result<()> {
    let app = create_committing("test_email_changes");

    app.scope(async || {
        rebuild_database(&app).await;
        let ann = ann(Locale::En).await?;
        let sam = create!(User::factory() { email: "sam@example.com" }).await?;
        let mail = mail::fake();
        ask(&app, &ann, NEW).await;
        let of_ann = confirm_token(&mail);
        ask(&app, &sam, NEW).await;
        let of_sam = confirm_token(&mail);

        let (first, second) = task::try_join!(email_changes::confirm(&of_ann), email_changes::confirm(&of_sam))?;

        let changed = [first, second]
            .iter()
            .filter(|confirmation| matches!(confirmation, Confirmation::Changed))
            .count();
        assert_eq!(changed, 1);
        assert_eq!(User::query().filter(User::email.eq(NEW)).count().await?, 1);

        Ok(())
    })
    .await
}

const EVIL: &str = "evil@example.com";

/// How many links to undo a change this address got.
fn undo_links_to(mail: &MailFake, email: &str) -> usize {
    mail.queued::<FromSite<EmailAddressChanged>>()
        .iter()
        .filter(|sent| sent.has_to(email))
        .count()
}

#[laravel::test]
async fn going_back_to_an_address_undoes_its_change(app: Application) -> laravel::Result<()> {
    let ann = ann(Locale::En).await?;
    let mail = mail::fake();
    change(&app, &mail, &ann, EVIL).await?;
    let first = undo_token(&mail);
    let stolen = User::find_or_fail(ann.id).await?;

    app.travel(1.days());
    ask(&app, &ann, OLD).await.assert_redirect_to("/profile");
    let back = confirm_token(&mail);
    app.get(format!("/profile/email/confirm?token={back}"))
        .await
        .assert_inertia()
        .equals("kind", "return");
    assert_eq!(confirm(&app, &back).await.as_deref(), Some("restored"));

    // The other address gets no link that would take the account back, even once the first one expires...
    assert_eq!(email_of(&ann).await?, OLD);
    assert_eq!(undo_links_to(&mail, EVIL), 0);
    mail.assert_queued_to::<FromSite<EmailChangeUndone>>(EVIL);
    assert_eq!(undo(&app, &first).await, None);
    let after = User::find_or_fail(ann.id).await?;
    assert!(after.session_key != stolen.session_key);
    app.travel(60.hours());
    assert_eq!(undo(&app, &undo_token(&mail)).await, None);
    assert_eq!(email_of(&ann).await?, OLD);

    Ok(())
}

#[laravel::test]
async fn an_older_address_has_the_last_word(app: Application) -> laravel::Result<()> {
    let ann = ann(Locale::En).await?;
    let mail = mail::fake();
    change(&app, &mail, &ann, EVIL).await?;
    let first = undo_token(&mail);
    app.travel(1.days());
    change(&app, &mail, &ann, NEW).await?;
    let of_evil = undo_token(&mail);
    assert_eq!(undo_links_to(&mail, EVIL), 1);

    // Later than the 3 days of the first change...
    app.travel(60.hours());
    app.get(format!("/profile/email/undo?token={first}"))
        .await
        .assert_inertia()
        .component("Profile/EmailLink")
        .equals("email", OLD);
    assert_eq!(undo(&app, &of_evil).await.as_deref(), Some("restored"));
    assert_eq!(email_of(&ann).await?, EVIL);
    assert_eq!(undo_links_to(&mail, OLD), 2);
    let again = undo_token(&mail);

    app.travel(259_199.seconds());
    assert_eq!(undo(&app, &again).await.as_deref(), Some("restored"));
    assert_eq!(email_of(&ann).await?, OLD);
    assert_eq!(undo(&app, &of_evil).await, None);

    Ok(())
}

#[laravel::test]
async fn every_older_address_gets_a_new_link_after_an_undo(app: Application) -> laravel::Result<()> {
    let ann = ann(Locale::En).await?;
    let mail = mail::fake();
    // A change of her own, then the one of a thief, then her way out...
    for email in [NEW, EVIL, "ann.safe@example.com"] {
        change(&app, &mail, &ann, email).await?;
    }

    assert_eq!(undo(&app, &undo_token(&mail)).await.as_deref(), Some("restored"));

    assert_eq!(email_of(&ann).await?, EVIL);
    assert_eq!(undo_links_to(&mail, OLD), 2);
    assert_eq!(undo_links_to(&mail, NEW), 2);
    assert_eq!(undo_links_to(&mail, EVIL), 1);

    Ok(())
}

#[laravel::test]
async fn a_request_that_waited_for_an_undo_is_refused(app: Application) -> laravel::Result<()> {
    let ann = ann(Locale::En).await?;
    let mail = mail::fake();
    change(&app, &mail, &ann, NEW).await?;
    // The account as a request read it, just before the undo that it then waits for...
    let stale = User::find_or_fail(ann.id).await?;
    undo(&app, &undo_token(&mail)).await;
    let changes = EmailChange::query().count().await?;

    app.post("/profile/email")
        .acting_as(&stale)
        .form([("email", EVIL)])
        .await
        .assert_redirect_to("/login");
    app.delete("/profile/sessions")
        .acting_as(&stale)
        .await
        .assert_redirect_to("/login");

    assert_eq!(EmailChange::query().count().await?, changes);
    assert!(sessions::end_others(&stale, "").await.is_err());

    Ok(())
}

#[laravel::test]
async fn an_undo_tells_the_replaced_address_without_a_link(app: Application) -> laravel::Result<()> {
    let ann = ann(Locale::En).await?;
    let mail = mail::fake();
    change(&app, &mail, &ann, NEW).await?;

    undo(&app, &undo_token(&mail)).await;

    mail.assert_queued_where::<FromSite<EmailChangeUndone>>(|sent| {
        sent.has_to(NEW)
            && sent
                .text()
                .is_some_and(|text| !text.contains("token=") && !text.contains(OLD))
    });

    Ok(())
}

#[laravel::test]
async fn the_link_to_undo_can_be_sent_again(app: Application) -> laravel::Result<()> {
    let ann = ann(Locale::En).await?;
    let mail = mail::fake();
    ask(&app, &ann, NEW).await;
    let token = confirm_token(&mail);
    let queue = queue::fake();
    confirm(&app, &token).await;
    queue.assert_pushed_times::<SendUndoLink>(1);
    drop(queue);
    let change = EmailChange::query().first_or_fail().await?;

    // The worker runs the job again when it stops before the end...
    for _ in 0..2 {
        app.job(SendUndoLink { change_id: change.id }).await.assert_succeeded();
    }

    assert_eq!(undo(&app, &undo_token(&mail)).await.as_deref(), Some("restored"));

    Ok(())
}

#[laravel::test]
async fn an_account_never_shows_its_session_key(_app: Application) -> laravel::Result<()> {
    let ann = ann(Locale::En).await?;

    assert!(!ann.session_key.as_str().is_empty());
    assert!(!json!(ann).to_string().contains(ann.session_key.as_str()));
    assert!(ann.session_key != User::factory().create().await?.session_key);

    Ok(())
}

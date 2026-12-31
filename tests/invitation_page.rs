use app::actions::memberships::{self, invitations};
use app::mail::{FromSite, SignInCode, SpaceInvitation};
use app::models::{EmailChange, Invitation, Role, Space, SpaceState, User};
use app::support::locale::Locale;
use app::testing::install;
use laravel::mail::{self, MailFake};
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

const LOU: &str = "lou@example.com";

/// A space at `/famille`, in French on a site in English, where Sam invited Lou.
async fn invited(mail: &MailFake) -> laravel::Result<(Space, User, String)> {
    install(Locale::En).await?;
    let family = create!(Space::factory() { name: "Famille", address: "famille" }).await?;
    let sam = create!(User::factory() { name: "Sam", email: "sam@example.com" }).await?;
    memberships::add(&sam, &family, Role::Manager).await?;
    let link = invite(mail, &sam, &family).await?;

    Ok((family, sam, link))
}

/// Invite Lou, and return the path of the link.
async fn invite(mail: &MailFake, by: &User, space: &Space) -> laravel::Result<String> {
    invitations::invite(by, space, LOU, Role::Member).await?.unwrap();
    let sent = mail.queued::<FromSite<SpaceInvitation>>();
    let url = &sent.last().expect("an invitation").mailable().email.url;

    Ok(url[url.find("/invitation?").expect("a link")..].to_owned())
}

/// Open a link in a new browser, whose cookies the answer holds.
async fn open(app: &Application, link: &str) -> TestResponse {
    let browser = app.get(link).await;
    browser.assert_redirect_to("/invitation");

    browser
}

async fn state(app: &Application, browser: &TestResponse) -> String {
    let page = app.get("/invitation").with_cookies_from(browser).await;
    page.assert_ok();

    page.assert_inertia()
        .prop("state")
        .unwrap()
        .as_str()
        .unwrap()
        .to_owned()
}

/// The invitation that waits in the space.
async fn id(space: &Space) -> laravel::Result<String> {
    Ok(invitations::waiting(space).await?[0].id.to_string())
}

async fn role_of_lou(space: &Space) -> laravel::Result<Option<Role>> {
    match User::find_by_email(LOU).await? {
        Some(lou) => memberships::role(&lou, space).await,
        None => Ok(None),
    }
}

#[laravel::test]
async fn a_new_person_gives_their_name_and_is_signed_in(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let (family, _, link) = invited(&mail).await?;
    let browser = open(&app, &link).await;

    app.get("/invitation")
        .with_cookies_from(&browser)
        .await
        .assert_ok()
        .assert_see_html(r#"<html lang="fr">"#)
        .assert_inertia()
        .component("Invitation")
        .equals("state", "new")
        .equals("locale", "fr")
        .equals("invitation.space", "Famille")
        .equals("invitation.role", "member")
        .equals("invitation.inviter", "Sam")
        .equals("invitation.email", LOU);

    let accept = async |name: &str| -> TestResponse {
        app.post("/invitation")
            .with_cookies_from(&browser)
            .form([("invitation", id(&family).await.unwrap()), ("name", name.to_owned())])
            .await
    };
    accept(" ")
        .await
        .assert_invalid_messages(&[("name", "Remplis ce champ.")]);
    let accepted = accept("Lou").await;

    accepted.assert_redirect_to("/famille");
    let lou = User::find_by_email(LOU).await?.expect("an account");
    accepted.assert_authenticated_as(&lou);
    assert_eq!((lou.name.as_str(), lou.superadmin), ("Lou", false));
    assert_eq!(role_of_lou(&family).await?, Some(Role::Member));

    Ok(())
}

#[laravel::test]
async fn opening_the_link_changes_nothing(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let (family, _, link) = invited(&mail).await?;

    for _ in 0..2 {
        let browser = open(&app, &link).await;
        assert_eq!(state(&app, &browser).await, "new");
    }

    assert!(User::find_by_email(LOU).await?.is_none());
    assert_eq!(invitations::waiting(&family).await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_forwarded_link_does_not_open_an_existing_account(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let (family, _, link) = invited(&mail).await?;
    let browser = open(&app, &link).await;
    // The account can also be created while the page is open...
    assert_eq!(state(&app, &browser).await, "new");
    create!(User::factory() { email: LOU }).await?;

    let refused = app
        .post("/invitation")
        .with_cookies_from(&browser)
        .form([("invitation", id(&family).await?), ("name", "Eve".to_owned())])
        .await;

    refused.assert_redirect_to("/invitation").assert_guest();
    assert_eq!(state(&app, &refused).await, "sign_in");
    assert_eq!(role_of_lou(&family).await?, None);

    Ok(())
}

#[laravel::test]
async fn a_code_leads_back_to_the_invitation(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let (family, _, link) = invited(&mail).await?;
    let lou = create!(User::factory() { email: LOU }).await?;
    let browser = open(&app, &link).await;
    let id = id(&family).await?;

    let asked = app
        .post("/invitation/session")
        .with_cookies_from(&browser)
        .form([("invitation", id.as_str())])
        .await;
    asked.assert_redirect_to("/login/code").assert_guest();
    let codes = mail.sent::<FromSite<SignInCode>>();
    let signed_in = app
        .post("/login/code")
        .with_cookies_from(&asked)
        .form([("code", codes.last().unwrap().mailable().email.code.as_str())])
        .await;
    signed_in
        .assert_redirect_to("/invitation")
        .assert_authenticated_as(&lou);
    assert_eq!(state(&app, &signed_in).await, "ready");
    app.post("/invitation")
        .with_cookies_from(&signed_in)
        .form([("invitation", id.as_str())])
        .await
        .assert_redirect_to("/famille");

    assert_eq!(role_of_lou(&family).await?, Some(Role::Member));

    Ok(())
}

#[laravel::test]
async fn someone_else_who_signs_in_is_not_held_by_the_invitation(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let (_, sam, link) = invited(&mail).await?;
    let browser = open(&app, &link).await;

    let asked = app
        .post("/login")
        .with_cookies_from(&browser)
        .form([("email", sam.email.as_str())])
        .await;
    let codes = mail.sent::<FromSite<SignInCode>>();
    app.post("/login/code")
        .with_cookies_from(&asked)
        .form([("code", codes.last().unwrap().mailable().email.code.as_str())])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&sam);

    Ok(())
}

#[laravel::test]
async fn an_account_that_changed_its_address_no_longer_accepts(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let (family, _, link) = invited(&mail).await?;
    let mut lou = create!(User::factory() { email: LOU }).await?;
    let browser = app.get(&link).acting_as(&lou).await;
    update!(lou {
        email: "lou.new@example.com"
    })
    .await?;

    app.post("/invitation")
        .acting_as(&lou)
        .with_cookies_from(&browser)
        .form([("invitation", id(&family).await?)])
        .await
        .assert_redirect_to("/invitation");
    assert_eq!(memberships::role(&lou, &family).await?, None);

    Ok(())
}

#[laravel::test]
async fn a_wait_before_the_next_code_is_explained(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let (family, _, link) = invited(&mail).await?;
    create!(User::factory() { email: LOU }).await?;
    let browser = open(&app, &link).await;
    let id = id(&family).await?;
    let ask = async || -> TestResponse {
        app.post("/invitation/session")
            .with_cookies_from(&browser)
            .form([("invitation", id.as_str())])
            .await
    };

    ask().await.assert_redirect_to("/login/code");
    ask().await.assert_invalid_messages(&[("email", "Trop de demandes.")]);

    Ok(())
}

#[laravel::test]
async fn another_account_can_sign_out_and_comes_back(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let (family, sam, link) = invited(&mail).await?;
    let browser = app.get(&link).acting_as(&sam).await;
    app.get("/invitation")
        .acting_as(&sam)
        .with_cookies_from(&browser)
        .await
        .assert_inertia()
        .equals("state", "other_account")
        .equals("user.name", "Sam");
    let id = id(&family).await?;

    app.post("/invitation")
        .acting_as(&sam)
        .with_cookies_from(&browser)
        .form([("invitation", id.as_str()), ("name", "Sam")])
        .await
        .assert_redirect_to("/invitation");
    let signed_out = app
        .delete("/invitation/session")
        .acting_as(&sam)
        .with_cookies_from(&browser)
        .form([("invitation", id.as_str())])
        .await;

    signed_out.assert_redirect_to("/invitation").assert_guest();
    assert_eq!(state(&app, &signed_out).await, "new");
    assert_eq!(invitations::waiting(&family).await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn two_tabs_never_mix_two_invitations(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let (family, sam, link) = invited(&mail).await?;
    let club = create!(Space::factory() { address: "club" }).await?;
    let to_club = invite(&mail, &sam, &club).await?;
    let first = open(&app, &link).await;
    let second = app.get(&to_club).with_cookies_from(&first).await;

    app.post("/invitation")
        .with_cookies_from(&second)
        .form([("invitation", id(&family).await?), ("name", "Lou".to_owned())])
        .await
        .assert_redirect_to("/invitation")
        .assert_guest();

    assert!(User::find_by_email(LOU).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn an_expired_used_cancelled_or_replaced_link_gives_nothing(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let (family, sam, replaced) = invited(&mail).await?;
    let used = invite(&mail, &sam, &family).await?;
    let browser = open(&app, &used).await;
    app.post("/invitation")
        .with_cookies_from(&browser)
        .form([("invitation", id(&family).await?), ("name", "Lou".to_owned())])
        .await
        .assert_redirect_to("/famille");
    let club = Space::factory().create().await?;
    let cancelled = invite(&mail, &sam, &club).await?;
    let waiting = invitations::waiting(&club).await?[0].id;
    invitations::cancel(&sam, &club, waiting).await?.unwrap();
    let expired = invite(&mail, &sam, &club).await?;
    app.travel(8.days());

    for link in [&replaced, &used, &cancelled, &expired, "/invitation?token=unknown"] {
        let browser = open(&app, link).await;
        assert_eq!(state(&app, &browser).await, "invalid", "{link}");
    }
    app.get("/invitation")
        .await
        .assert_ok()
        .assert_see_html(r#"<html lang="en">"#)
        .assert_inertia()
        .equals("state", "invalid")
        .equals("invitation", serde_json::Value::Null);
    // The form of a page left open...
    app.post("/invitation")
        .with_cookies_from(&browser)
        .form([("invitation", Invitation::query().first_or_fail().await?.id.to_string())])
        .await
        .assert_redirect_to("/invitation");
    assert_eq!(role_of_lou(&club).await?, None);

    Ok(())
}

#[laravel::test]
async fn a_closed_space_takes_nobody_until_it_reopens(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let (family, _, link) = invited(&mail).await?;
    let browser = open(&app, &link).await;
    let accept = async || -> TestResponse {
        app.post("/invitation")
            .with_cookies_from(&browser)
            .form([("invitation", id(&family).await.unwrap()), ("name", "Lou".to_owned())])
            .await
    };
    let mut closing = family.clone();
    update!(closing {
        state: SpaceState::Closed
    })
    .await?;

    assert_eq!(state(&app, &browser).await, "closed");
    accept().await.assert_redirect_to("/invitation").assert_guest();
    // Reopened, at another address...
    update!(closing {
        state: SpaceState::Open,
        address: "tribu"
    })
    .await?;

    app.post("/invitation")
        .with_cookies_from(&browser)
        .form([("invitation", id(&family).await?), ("name", "Lou".to_owned())])
        .await
        .assert_redirect_to("/tribu");

    Ok(())
}

#[laravel::test]
async fn an_address_that_someone_just_left_must_wait(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let (family, sam, link) = invited(&mail).await?;
    let now = laravel::now().timestamp();
    create!(EmailChange {
        user_id: sam.id,
        old_email: LOU,
        new_email: "sam@example.com",
        expires_at: now,
        confirmed_at: now,
        undo_until: now + 1.hour()
    })
    .await?;
    let browser = open(&app, &link).await;

    assert_eq!(state(&app, &browser).await, "reserved");
    app.post("/invitation")
        .with_cookies_from(&browser)
        .form([("invitation", id(&family).await?), ("name", "Lou".to_owned())])
        .await
        .assert_redirect_to("/invitation")
        .assert_guest();
    app.travel(90.minutes());
    assert_eq!(state(&app, &browser).await, "new");

    Ok(())
}

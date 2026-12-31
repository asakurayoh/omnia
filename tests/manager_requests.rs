//! Removing a manager, or giving them a lower role, with their agreement.

use app::actions::memberships::manager_requests::{self, Refused};
use app::actions::memberships::{self, invitations};
use app::mail::{Answer, FromSite, ManagerAgreement, ManagerRequestAnswered, ManagerRequestDecided};
use app::models::{ManagerChange, ManagerRequest, Membership, Role, Space, SpaceState, User};
use app::support::journal::{details, title};
use app::support::locale::Locale;
use app::testing::{create_committing, install, journal, rebuild_database};
use laravel::http::Method;
use laravel::lang;
use laravel::mail::{self, MailFake};
use laravel::model::{create, update};
use laravel::task;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

/// A space in English at `/family`, with two managers, Sam and Kim, and a member, Lou.
struct Family {
    /// The superadmin, who isn't a member.
    ann: User,
    space: Space,
    sam: User,
    kim: User,
    lou: User,
    /// Of Kim.
    membership: Membership,
}

async fn family() -> laravel::Result<Family> {
    let ann = install(Locale::En).await?;
    let space = create!(Space::factory() { name: "Family", address: "family", language: Locale::En }).await?;
    let sam = create!(User::factory() { name: "Sam", email: "sam@example.com" }).await?;
    let kim = create!(User::factory() { name: "Kim", email: "kim@example.com" }).await?;
    let lou = create!(User::factory() { name: "Lou", email: "lou@example.com" }).await?;
    memberships::add(&sam, &space, Role::Manager).await?;
    let membership = memberships::add(&kim, &space, Role::Manager).await?;
    memberships::add(&lou, &space, Role::Member).await?;

    Ok(Family {
        ann,
        space,
        sam,
        kim,
        lou,
        membership,
    })
}

impl Family {
    /// Sam asks Kim.
    async fn ask(&self, change: ManagerChange) -> laravel::Result<ManagerRequest> {
        manager_requests::ask(&self.sam, &self.space, self.membership.id, change)
            .await?
            .unwrap();

        self.waiting().await.map(Option::unwrap)
    }

    async fn waiting(&self) -> laravel::Result<Option<ManagerRequest>> {
        manager_requests::waiting(&self.space)
            .await
            .map(|mut waiting| waiting.pop())
    }

    async fn role_of_kim(&self) -> laravel::Result<Option<Role>> {
        memberships::role(&self.kim, &self.space).await
    }

    /// The actions of the journal, and who did them.
    async fn journal(&self) -> laravel::Result<Vec<(String, String)>> {
        let entries = journal(&self.space).await?;

        Ok(entries
            .into_iter()
            .map(|(who, action, _)| (who.unwrap_or_default(), action))
            .collect())
    }
}

fn answered(mail: &MailFake, to: &str, answer: Answer) {
    mail.assert_queued_where::<FromSite<ManagerRequestAnswered>>(|sent| {
        sent.has_to(to) && sent.mailable().email.answer == answer
    });
}

fn decided(mail: &MailFake, to: &str, answer: Answer) {
    mail.assert_queued_where::<FromSite<ManagerRequestDecided>>(|sent| {
        sent.has_to(to) && sent.mailable().email.answer == answer
    });
}

fn entries(expected: &[(&str, &str)]) -> Vec<(String, String)> {
    expected
        .iter()
        .map(|(who, action)| ((*who).to_owned(), (*action).to_owned()))
        .collect()
}

#[laravel::test]
async fn a_manager_who_accepts_is_removed_at_once() -> laravel::Result<()> {
    let app = create_committing("test_requests_accepted");

    app.scope(async || {
        rebuild_database(&app).await;
        let family = family().await?;
        let mail = mail::fake();

        let request = family.ask(ManagerChange::Removal).await?;
        assert_eq!(family.role_of_kim().await?, Some(Role::Manager));
        let url = format!("/family/agreement/{}", request.id);
        mail.assert_queued_where::<FromSite<ManagerAgreement>>(|sent| {
            sent.has_to("kim@example.com") && sent.html().is_some_and(|html| html.contains(&url))
        });

        let accepted = manager_requests::accept(&family.kim, &family.space, request.id).await?;

        assert!(matches!(accepted, Ok(ManagerChange::Removal)));
        assert_eq!(family.role_of_kim().await?, None);
        assert!(family.waiting().await?.is_none());
        answered(&mail, "sam@example.com", Answer::Accepted);
        decided(&mail, "kim@example.com", Answer::Accepted);
        let details = json!({ "name": "Kim", "email": "kim@example.com", "change": "removal" });
        assert_eq!(
            journal(&family.space).await?,
            [
                (
                    Some("Sam".to_owned()),
                    "manager_request.sent".to_owned(),
                    details.clone()
                ),
                (Some("Kim".to_owned()), "manager_request.accepted".to_owned(), details),
                (
                    Some("Kim".to_owned()),
                    "member.removed".to_owned(),
                    json!({ "name": "Kim", "email": "kim@example.com", "role": "manager" })
                ),
            ]
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn two_requests_accepted_at_the_same_time_leave_one_manager() -> laravel::Result<()> {
    let app = create_committing("test_requests_race");

    app.scope(async || {
        rebuild_database(&app).await;
        let family = family().await?;
        let _mail = mail::fake();
        let about_kim = family.ask(ManagerChange::Removal).await?;
        let members = memberships::members(&family.space).await?;
        let sam = members.iter().find(|member| member.user_id == family.sam.id).unwrap();
        manager_requests::ask(&family.kim, &family.space, sam.id, ManagerChange::Reader)
            .await?
            .unwrap();
        let waiting = manager_requests::waiting(&family.space).await?;
        let about_sam = waiting.iter().find(|request| request.id != about_kim.id).unwrap();

        let accepted = task::map(
            [(&family.kim, about_kim.id), (&family.sam, about_sam.id)],
            2,
            async |(manager, id)| -> laravel::Result<bool> {
                let accepted = manager_requests::accept(manager, &family.space, id).await?;
                assert!(matches!(accepted, Ok(_) | Err(Refused::Gone)), "{accepted:?}");

                Ok(accepted.is_ok())
            },
        )
        .await?;

        assert_eq!(accepted.iter().filter(|accepted| **accepted).count(), 1);
        assert_eq!(memberships::managers(&family.space).await?.len(), 1);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_journal_keeps_every_step() -> laravel::Result<()> {
    let app = create_committing("test_requests_journal");

    app.scope(async || {
        rebuild_database(&app).await;
        let family = family().await?;
        let _mail = mail::fake();
        let space = &family.space;

        family.ask(ManagerChange::Member).await?;
        manager_requests::cancel(&family.sam, space, family.membership.id)
            .await?
            .unwrap();
        let request = family.ask(ManagerChange::Member).await?;
        manager_requests::refuse(&family.kim, space, request.id).await?.unwrap();
        manager_requests::reject(&family.ann, space, request.id).await?.unwrap();
        let request = family.ask(ManagerChange::Member).await?;
        app.travel(7.days());
        manager_requests::approve(&family.ann, space, request.id)
            .await?
            .unwrap();

        let ann = family.ann.name.as_str();
        assert_eq!(
            family.journal().await?,
            entries(&[
                ("Sam", "manager_request.sent"),
                ("Sam", "manager_request.cancelled"),
                ("Sam", "manager_request.sent"),
                ("Kim", "manager_request.refused"),
                (ann, "manager_request.rejected"),
                ("Sam", "manager_request.sent"),
                (ann, "manager_request.approved"),
                (ann, "member.role_changed"),
            ])
        );
        let entries = journal(space).await?;
        assert_eq!(
            (&entries[4].2["after"], &entries[6].2["after"]),
            (&json!("refusal"), &json!("silence"))
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_request_ends_when_the_person_leaves() -> laravel::Result<()> {
    let app = create_committing("test_requests_ended");

    app.scope(async || {
        rebuild_database(&app).await;
        let family = family().await?;
        let _mail = mail::fake();
        let request = family.ask(ManagerChange::Member).await?;

        memberships::leave(&family.kim, &family.space).await?.unwrap();

        assert!(family.waiting().await?.is_none());
        app.travel(7.days());
        let approved = manager_requests::approve(&family.ann, &family.space, request.id).await?;
        assert!(matches!(approved, Err(Refused::Gone)));
        assert_eq!(
            family.journal().await?[1..],
            entries(&[("Kim", "member.left"), ("Kim", "manager_request.ended")])
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_removed_manager_cannot_come_back_with_an_old_invitation(_app: Application) -> laravel::Result<()> {
    let mut family = family().await?;
    let _mail = mail::fake();
    invitations::invite(&family.sam, &family.space, "kim.new@example.com", Role::Reader)
        .await?
        .unwrap();
    update!(family.kim {
        email: "kim.new@example.com"
    })
    .await?;

    let request = family.ask(ManagerChange::Removal).await?;
    manager_requests::accept(&family.kim, &family.space, request.id)
        .await?
        .unwrap();

    assert!(invitations::waiting(&family.space).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_request_is_refused_when_no_other_manager_would_remain(app: Application) -> laravel::Result<()> {
    let family = family().await?;
    let _mail = mail::fake();
    let request = family.ask(ManagerChange::Member).await?;
    // Behind the back of the actions, which would end the request...
    Membership::query()
        .filter(Membership::user_id.eq(family.sam.id))
        .update()
        .role(Role::Reader)
        .await?;

    // Who asks must be the other manager...
    let asked = manager_requests::ask(&family.sam, &family.space, family.membership.id, ManagerChange::Member).await?;
    assert!(matches!(asked, Err(Refused::NotAllowed)));
    // Checked again when the change is made, by the person or by a superadmin...
    let accepted = manager_requests::accept(&family.kim, &family.space, request.id).await?;
    assert!(matches!(accepted, Err(Refused::LastManager)));
    app.travel(7.days());
    let approved = manager_requests::approve(&family.ann, &family.space, request.id).await?;
    assert!(matches!(approved, Err(Refused::LastManager)));
    assert_eq!(family.role_of_kim().await?, Some(Role::Manager));

    Ok(())
}

#[laravel::test]
async fn the_requests_of_someone_who_is_no_longer_a_manager_end(_app: Application) -> laravel::Result<()> {
    let family = family().await?;
    let _mail = mail::fake();
    let eve = User::factory().create().await?;
    let eves = memberships::add(&eve, &family.space, Role::Manager).await?;
    let request = family.ask(ManagerChange::Member).await?;
    manager_requests::ask(&family.kim, &family.space, eves.id, ManagerChange::Reader)
        .await?
        .unwrap();

    // Kim is no longer a manager: this ends the request that Kim made about Eve...
    manager_requests::accept(&family.kim, &family.space, request.id)
        .await?
        .unwrap();

    assert!(family.waiting().await?.is_none());
    let asked = manager_requests::ask(&family.kim, &family.space, eves.id, ManagerChange::Reader).await?;
    assert!(matches!(asked, Err(Refused::NotAllowed)));

    Ok(())
}

#[laravel::test]
async fn a_refusal_is_final_for_the_person_but_not_for_the_one_who_asked(_app: Application) -> laravel::Result<()> {
    let family = family().await?;
    let _mail = mail::fake();
    let request = family.ask(ManagerChange::Removal).await?;
    manager_requests::refuse(&family.kim, &family.space, request.id)
        .await?
        .unwrap();

    let accepted = manager_requests::accept(&family.kim, &family.space, request.id).await?;
    assert!(matches!(accepted, Err(Refused::TooLate)));
    let cancelled = manager_requests::cancel(&family.sam, &family.space, family.membership.id).await?;
    assert!(cancelled.is_ok() && family.waiting().await?.is_none());

    Ok(())
}

#[laravel::test]
async fn only_a_superadmin_decides_even_while_the_space_is_closed(app: Application) -> laravel::Result<()> {
    let mut family = family().await?;
    let _mail = mail::fake();
    let request = family.ask(ManagerChange::Removal).await?;
    manager_requests::refuse(&family.kim, &family.space, request.id)
        .await?
        .unwrap();
    let path = format!("/admin/spaces/{}/requests/{}", family.space.id, request.id);

    for user in [&family.sam, &family.kim, &family.lou] {
        for method in [Method::POST, Method::DELETE] {
            app.request(method, &path).acting_as(user).await.assert_not_found();
        }
    }
    assert!(family.waiting().await?.is_some());

    update!(family.space { state: SpaceState::Closed }).await?;
    app.post(&path).acting_as(&family.ann).await;
    assert_eq!(family.role_of_kim().await?, None);

    Ok(())
}

#[laravel::test]
async fn one_request_at_a_time_and_only_about_another_manager(_app: Application) -> laravel::Result<()> {
    let family = family().await?;
    let _mail = mail::fake();
    let ask =
        async |by: &User, member: u64| manager_requests::ask(by, &family.space, member, ManagerChange::Reader).await;
    let lou = memberships::members(&family.space).await?;
    let lou = lou.iter().find(|member| member.user_id == family.lou.id).unwrap();

    assert!(matches!(ask(&family.sam, lou.id).await?, Err(Refused::NotManager)));
    assert!(matches!(
        ask(&family.kim, family.membership.id).await?,
        Err(Refused::Yourself)
    ));
    assert!(ask(&family.sam, family.membership.id).await?.is_ok());
    assert!(matches!(
        ask(&family.sam, family.membership.id).await?,
        Err(Refused::AlreadyAsked)
    ));

    Ok(())
}

#[laravel::test]
async fn asking_and_cancelling_again_and_again_must_wait(_app: Application) -> laravel::Result<()> {
    let family = family().await?;
    let _mail = mail::fake();
    for _ in 0..5 {
        family.ask(ManagerChange::Reader).await?;
        manager_requests::cancel(&family.sam, &family.space, family.membership.id)
            .await?
            .unwrap();
    }

    let asked = manager_requests::ask(&family.sam, &family.space, family.membership.id, ManagerChange::Reader).await?;

    assert!(matches!(asked, Err(Refused::TooSoon(_))));

    Ok(())
}

#[laravel::test]
async fn a_superadmin_decides_only_after_a_refusal_or_7_days(app: Application) -> laravel::Result<()> {
    let family = family().await?;
    let mail = mail::fake();
    let decide = async |method: Method, id: &str| -> TestResponse {
        app.request(method, format!("/admin/spaces/{}/requests/{id}", family.space.id))
            .acting_as(&family.ann)
            .await
    };
    let requests = async || -> laravel::Result<Vec<Value>> {
        let page = app
            .get(format!("/admin/spaces/{}", family.space.id))
            .acting_as(&family.ann)
            .await;

        Ok(serde_json::from_value(
            page.assert_inertia().prop("space.requests").unwrap().clone(),
        )?)
    };
    let id = family.ask(ManagerChange::Member).await?.id.to_string();

    // Too early...
    app.travel(6.days());
    for method in [Method::POST, Method::DELETE] {
        decide(method, &id).await;
    }
    assert!(requests().await?.is_empty());
    assert!(family.waiting().await?.is_some());
    assert_eq!(family.role_of_kim().await?, Some(Role::Manager));

    // Once Kim refused, the superadmin refuses too...
    app.delete(format!("/family/agreement/{id}"))
        .acting_as(&family.kim)
        .await
        .assert_redirect_to("/family/members");
    answered(&mail, "sam@example.com", Answer::Refused);
    let shown = requests().await?;
    assert_eq!(
        shown,
        [json!({
            "id": id,
            "name": "Kim",
            "asker": "Sam",
            "change": "member",
            "refused": true,
            "decision": format!("/admin/spaces/{}/requests/{id}", family.space.id),
        })]
    );
    decide(Method::DELETE, &id)
        .await
        .assert_redirect_to(format!("/admin/spaces/{}", family.space.id));
    assert_eq!(family.role_of_kim().await?, Some(Role::Manager));
    assert!(family.waiting().await?.is_none());
    answered(&mail, "sam@example.com", Answer::Rejected);
    decided(&mail, "kim@example.com", Answer::Rejected);

    // Without an answer within 7 days, Kim can no longer accept, and the superadmin does...
    let id = family.ask(ManagerChange::Member).await?.id.to_string();
    app.travel(7.days());
    app.post(format!("/family/agreement/{id}"))
        .acting_as(&family.kim)
        .await
        .assert_redirect_to(format!("/family/agreement/{id}"));
    assert_eq!(family.role_of_kim().await?, Some(Role::Manager));
    assert_eq!(requests().await?[0]["refused"], false);
    decide(Method::POST, &id).await;
    assert_eq!(family.role_of_kim().await?, Some(Role::Member));
    answered(&mail, "sam@example.com", Answer::Approved);
    decided(&mail, "kim@example.com", Answer::Approved);

    Ok(())
}

#[laravel::test]
async fn a_superadmin_cannot_decide_through_another_space(app: Application) -> laravel::Result<()> {
    let family = family().await?;
    let _mail = mail::fake();
    let club = Space::factory().create().await?;
    let id = family.ask(ManagerChange::Removal).await?.id;
    app.travel(7.days());

    app.post(format!("/admin/spaces/{}/requests/{id}", club.id))
        .acting_as(&family.ann)
        .await;

    assert_eq!(family.role_of_kim().await?, Some(Role::Manager));

    Ok(())
}

#[laravel::test]
async fn the_link_asks_to_sign_in_then_works_for_the_person_only(app: Application) -> laravel::Result<()> {
    let family = family().await?;
    let _mail = mail::fake();
    let id = family.ask(ManagerChange::Removal).await?.id;
    let path = format!("/family/agreement/{id}");
    let stranger = User::factory().create().await?;

    app.get(&path).await.assert_redirect_to("/login");
    app.post(&path).await.assert_redirect_to("/login");
    for other in [&family.sam, &family.lou, &family.ann, &stranger] {
        app.get(&path).acting_as(other).await.assert_not_found();
        for method in [Method::POST, Method::DELETE] {
            app.request(method, &path).acting_as(other).await;
        }
    }
    let request = family.waiting().await?.unwrap();
    assert!(!request.waits_for_superadmin());
    assert_eq!(family.role_of_kim().await?, Some(Role::Manager));

    // Opening it changes nothing...
    app.get(format!("/family/accord/{id}"))
        .acting_as(&family.kim)
        .await
        .assert_redirect_to(&path);
    app.get(&path)
        .acting_as(&family.kim)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Spaces/Agreement")
        .equals("state", "ready")
        .equals("request.asker", "Sam")
        .equals("request.change", "removal")
        .equals("answer", &path);
    assert_eq!(family.role_of_kim().await?, Some(Role::Manager));

    let accepted = app.post(&path).acting_as(&family.kim).await;
    accepted.assert_redirect_to("/");
    app.get("/")
        .acting_as(&family.kim)
        .with_cookies_from(&accepted)
        .await
        .assert_inertia()
        .flash("toast", "You left “Family”.");
    app.get(&path).acting_as(&family.kim).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_page_says_when_the_request_can_no_longer_be_accepted(app: Application) -> laravel::Result<()> {
    let family = family().await?;
    let _mail = mail::fake();
    let id = family.ask(ManagerChange::Reader).await?.id;
    let path = format!("/family/agreement/{id}");
    let state = async |expected: &str| {
        app.get(&path)
            .acting_as(&family.kim)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("state", expected);
    };

    state("ready").await;
    app.post(&path)
        .acting_as(&family.kim)
        .await
        .assert_redirect_to("/family");
    // No longer a manager, but still in the space...
    assert_eq!(family.role_of_kim().await?, Some(Role::Reader));
    state("over").await;

    Ok(())
}

#[laravel::test]
async fn the_members_page_asks_shows_and_cancels(app: Application) -> laravel::Result<()> {
    let family = family().await?;
    let _mail = mail::fake();
    let path = format!("/family/members/{}/request", family.membership.id);
    let toast = async |answer: TestResponse, message: &str| {
        answer.assert_redirect_to("/family/members");
        app.get("/family/members")
            .acting_as(&family.sam)
            .with_cookies_from(&answer)
            .await
            .assert_inertia()
            .flash("toast", message);
    };
    let ask = async |form: &[(&str, &str)]| app.post(&path).acting_as(&family.sam).form(form.to_vec()).await;

    let ask_link = async || {
        let page = app.get("/family/members").acting_as(&family.sam).await;

        // Kim comes first, by name...
        page.assert_inertia().prop("members.0.ask").cloned()
    };
    assert_eq!(ask_link().await, Some(json!(path)));

    // Without a choice, nobody is removed by mistake...
    ask(&[]).await.assert_invalid(&["change"]);
    ask(&[("change", "manager")]).await.assert_invalid(&["change"]);
    toast(ask(&[("change", "reader")]).await, "The request was sent.").await;
    toast(
        ask(&[("change", "reader")]).await,
        "A request already waits for this person.",
    )
    .await;

    assert_eq!(ask_link().await, Some(Value::Null));
    let id = family.waiting().await?.unwrap().id;
    for (user, cancel, answer) in [
        (&family.sam, json!(path), Value::Null),
        (&family.kim, Value::Null, json!(format!("/family/agreement/{id}"))),
    ] {
        app.get("/family/members")
            .acting_as(user)
            .await
            .assert_inertia()
            .equals("requests.0.change", "reader")
            .equals("requests.0.waitsForSuperadmin", false)
            .equals("requests.0.cancel", cancel)
            .equals("requests.0.answer", answer);
    }

    // Only the person who asked cancels...
    app.delete(&path)
        .acting_as(&family.kim)
        .await
        .assert_redirect_to("/family/members");
    assert!(family.waiting().await?.is_some());
    // Even once a superadmin could decide...
    app.travel(7.days());
    toast(
        app.delete(&path).acting_as(&family.sam).await,
        "The request was cancelled.",
    )
    .await;
    assert!(family.waiting().await?.is_none());

    Ok(())
}

#[laravel::test]
async fn the_emails_are_in_the_language_of_the_space(_app: Application) -> laravel::Result<()> {
    let mut family = family().await?;
    update!(family.space { language: Locale::Fr }).await?;
    let mail = mail::fake();

    let id = family.ask(ManagerChange::Removal).await?.id;
    manager_requests::accept(&family.kim, &family.space, id).await?.unwrap();

    mail.assert_queued_where::<FromSite<ManagerAgreement>>(|sent| {
        sent.subject() == "« Family » : ton accord est nécessaire"
    });
    mail.assert_queued_where::<FromSite<ManagerRequestAnswered>>(|sent| {
        sent.text()
            .is_some_and(|text| text.contains("Kim a accepté ta demande."))
    });
    mail.assert_queued_where::<FromSite<ManagerRequestDecided>>(|sent| {
        sent.text().is_some_and(|text| text.contains("Tu n'as plus accès"))
    });

    Ok(())
}

#[laravel::test]
async fn the_emails_say_what_was_decided(_app: Application) -> laravel::Result<()> {
    let effects = [
        (ManagerChange::Member, "now a member"),
        (ManagerChange::Reader, "now a reader"),
        (ManagerChange::Removal, "no longer ha"),
    ];
    for (change, effect) in effects {
        for (answer, says, changes) in [
            (Answer::Accepted, "accepted", true),
            (Answer::Approved, "An administrator of the site accepted", true),
            (Answer::Rejected, "An administrator of the site refused", false),
        ] {
            let emails = [
                mail::render(ManagerRequestAnswered::new("Family", "Kim", change, answer))?,
                mail::render(ManagerRequestDecided::new("Family", "Sam", change, answer))?,
            ];
            for email in emails {
                let text = email
                    .text()
                    .unwrap_or_default()
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ");
                assert!(text.contains(says), "{answer:?}: {text}");
                assert_eq!(text.contains(effect), changes, "{change:?}, {answer:?}: {text}");
            }
        }
    }

    Ok(())
}

#[laravel::test]
async fn the_journal_names_the_requests_in_both_languages(_app: Application) {
    let entry = json!({ "name": "Kim", "email": "kim@example.com", "change": "removal", "after": "silence" });
    let shown = || -> Vec<_> {
        let details = details(&entry).into_iter();
        details
            .map(|detail| format!("{}: {}", detail.label, detail.value))
            .collect()
    };

    lang::set_locale("en");
    assert_eq!(
        title("manager_request.refused").unwrap(),
        "Request refused by the manager"
    );
    assert_eq!(
        shown()[2..],
        [
            "Change requested: Removal from the space",
            "Decided after: 7 days without an answer"
        ]
    );
    lang::set_locale("fr");
    assert_eq!(
        title("manager_request.refused").unwrap(),
        "Demande refusée par le responsable"
    );
    assert_eq!(
        shown()[2..],
        [
            "Changement demandé: Retrait de l'espace",
            "Décidé après: 7 jours sans réponse"
        ]
    );
}

#[laravel::test]
async fn a_request_also_ends_when_the_person_who_asked_leaves(_app: Application) -> laravel::Result<()> {
    let family = family().await?;
    let mail = mail::fake();
    let request = family.ask(ManagerChange::Member).await?;

    memberships::leave(&family.sam, &family.space).await?.unwrap();

    let refused = manager_requests::refuse(&family.kim, &family.space, request.id).await?;
    assert!(matches!(refused, Err(Refused::Gone)));
    mail.assert_queued_times::<FromSite<ManagerRequestAnswered>>(0);

    Ok(())
}

#[laravel::test]
async fn the_role_forced_by_the_developer_toolbar_ends_the_requests_too(_app: Application) -> laravel::Result<()> {
    let family = family().await?;
    let _mail = mail::fake();
    family.ask(ManagerChange::Member).await?;

    memberships::force_role(&family.kim, &family.space, Role::Reader).await?;

    assert!(family.waiting().await?.is_none());

    Ok(())
}

use std::collections::BTreeSet;

use app::testing::{create_local, sources};
use laravel::testing::prelude::*;

#[laravel::test(app = create_local)]
async fn the_page_previews_the_first_email_by_default(app: Application) {
    app.get("/_dev/mail")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dev/Mail")
        .contains("previews", json!({ "key": "test-email", "name": "Test Email" }))
        .equals(
            "selected",
            json!({ "email": "test-email", "locale": "en", "format": "html", "width": "desktop" }),
        )
        .equals("email.subject", "Omnia can send emails")
        .satisfies("email.html", |html: String| html.contains("Hello ann@example.com,"))
        .satisfies("email.text", |text: String| text.contains("Hello ann@example.com,"));
}

#[laravel::test(app = create_local)]
async fn the_address_keeps_the_choices(app: Application) {
    app.get("/_dev/mail?email=test-email&locale=fr&format=text&width=phone")
        .await
        .assert_ok()
        .assert_inertia()
        .equals(
            "selected",
            json!({ "email": "test-email", "locale": "fr", "format": "text", "width": "phone" }),
        )
        .equals("email.subject", "Omnia peut envoyer des courriels")
        .satisfies("email.html", |html: String| html.contains("Bonjour ann@example.com,"))
        .satisfies("email.text", |text: String| text.contains("Bonjour ann@example.com,"));
}

#[laravel::test(app = create_local)]
async fn an_unknown_choice_falls_back_to_the_default(app: Application) {
    app.get("/_dev/mail?email=nothing&locale=es&format=pdf&width=watch")
        .await
        .assert_ok()
        .assert_inertia()
        .equals(
            "selected",
            json!({ "email": "test-email", "locale": "en", "format": "html", "width": "desktop" }),
        );
}

#[laravel::test]
async fn the_page_does_not_exist_outside_local(app: Application) {
    app.get("/_dev/mail").await.assert_not_found();
}

#[laravel::test]
async fn every_email_has_a_preview(_app: Application) {
    let previewed: BTreeSet<String> = app::mail::previews().iter().map(|preview| preview.key()).collect();
    let found = mailables_of(&sources("src", &["rs"]));
    let mailables: BTreeSet<String> = found.iter().cloned().collect();

    assert!(mailables.contains("test-email"), "the search for emails finds nothing");
    assert_eq!(mailables.len(), found.len(), "two emails share a name: {found:?}");
    let missing: Vec<_> = mailables.difference(&previewed).collect();
    assert!(missing.is_empty(), "add a preview in src/mail/mod.rs for: {missing:?}");
}

/// The emails in the source code: Rust can't list the types that implement `Mailable`...
fn mailables_of(source: &str) -> Vec<String> {
    let derived = source
        .split("derive(")
        .skip(1)
        .filter_map(|rest| rest.split_once(')'))
        .filter(|(traits, _)| traits.split([',', ':']).any(|name| name.trim() == "Mailable"))
        .filter_map(|(_, item)| item.split_once("struct ").map(|(_, name)| name));
    // Not `FromSite<M>`, which wraps any email...
    let implemented = source
        .split("Mailable for ")
        .skip(1)
        .filter(|rest| !rest.trim_start_matches(char::is_alphanumeric).starts_with('<'));

    derived.chain(implemented).map(type_name).collect()
}

fn type_name(source: &str) -> String {
    let end = source
        .find(|character: char| !character.is_alphanumeric())
        .unwrap_or(source.len());

    source[..end].kebab()
}

#[test]
fn the_search_finds_every_way_to_write_an_email() {
    let source = r#"
        use laravel::mail::{Mailable, Message};
        struct Address { email: String }
        #[derive(Clone, Mailable)]
        #[mail(subject = "Hi")]
        pub struct FirstEmail { name: String }
        #[derive(Clone)]
        struct Other;
        impl Mailable for SecondEmail {}
        impl<M: Mailable> Mailable for Wrapper<M> {}
    "#;

    assert_eq!(mailables_of(source), ["first-email", "second-email"]);
}

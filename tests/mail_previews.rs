use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use laravel::testing::prelude::*;

fn local() -> Application {
    app::testing::configure_without_database()
        .with_env("APP_ENV", "local")
        .create()
}

#[laravel::test(app = local)]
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

#[laravel::test(app = local)]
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

#[laravel::test(app = local)]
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
    let found = mailables_in(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"));
    let mailables: BTreeSet<String> = found.iter().cloned().collect();

    assert!(mailables.contains("test-email"), "the search for emails finds nothing");
    assert_eq!(mailables.len(), found.len(), "two emails share a name: {found:?}");
    let missing: Vec<_> = mailables.difference(&previewed).collect();
    assert!(missing.is_empty(), "add a preview in src/mail/mod.rs for: {missing:?}");
}

/// The emails in the source code: Rust can't list the types that implement `Mailable`...
fn mailables_in(directory: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(mailables_in(&path));
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.extend(mailables_of(&fs::read_to_string(path).unwrap()));
        }
    }
    found
}

fn mailables_of(source: &str) -> Vec<String> {
    let derived = source
        .split("derive(")
        .skip(1)
        .filter_map(|rest| rest.split_once(')'))
        .filter(|(traits, _)| traits.split([',', ':']).any(|name| name.trim() == "Mailable"))
        .filter_map(|(_, item)| item.split_once("struct ").map(|(_, name)| name));
    let implemented = source.split("Mailable for ").skip(1);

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
    "#;

    assert_eq!(mailables_of(source), ["first-email", "second-email"]);
}

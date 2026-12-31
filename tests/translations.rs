use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use app::testing::sources;
use serde::Deserialize;

/// The texts that only Laravel's own views use, like the footer of the emails.
const FRAMEWORK_TEXTS: [&str; 1] = ["All rights reserved."];

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Translation {
    Text(String),
    /// The forms of a plural, by category.
    Plural(BTreeMap<String, String>),
}

impl Translation {
    fn forms(&self) -> Vec<&str> {
        match self {
            Self::Text(text) => vec![text],
            Self::Plural(forms) => forms.values().map(String::as_str).collect(),
        }
    }

    fn is_empty(&self) -> bool {
        self.forms().iter().all(|form| form.trim().is_empty())
    }
}

#[test]
fn every_text_has_a_french_translation() {
    let french = french();
    let missing: Vec<_> = server_texts()
        .into_iter()
        .filter(|text| french.get(text).is_none_or(Translation::is_empty))
        .collect();
    let empty: Vec<_> = french.iter().filter(|(_, french)| french.is_empty()).collect();

    assert!(missing.is_empty(), "add to lang/fr.json: {missing:?}");
    assert!(empty.is_empty(), "translate in lang/fr.json: {empty:?}");
}

#[test]
fn every_french_translation_is_used() {
    let server = server_texts();
    let pages = sources("resources/js", &["ts", "tsx"]);
    let unused: Vec<_> = french()
        .into_keys()
        .filter(|text| !FRAMEWORK_TEXTS.contains(&text.as_str()))
        .filter(|text| !server.contains(text) && !is_quoted_in(&pages, text))
        .collect();

    assert!(unused.is_empty(), "remove from lang/fr.json: {unused:?}");
}

#[test]
fn translations_keep_the_placeholders() {
    for (english, french) in french() {
        for form in french.forms() {
            assert_eq!(
                placeholders(&english),
                placeholders(form),
                "in the French of {english:?}"
            );
        }
    }
}

fn french() -> BTreeMap<String, Translation> {
    serde_json::from_str(&fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/lang/fr.json")).unwrap()).unwrap()
}

/// The texts of the Rust code and the views. TypeScript itself refuses a text without a translation in the pages.
fn server_texts() -> BTreeSet<String> {
    let texts = texts_of(&(sources("src", &["rs"]) + &sources("resources/views", &["html"])));
    assert!(texts.contains("Emails work"), "the search for texts finds nothing");

    texts
}

fn is_quoted_in(source: &str, text: &str) -> bool {
    source.contains(&format!("'{text}'")) || source.contains(&format!("{text:?}"))
}

/// The texts that Laravel translates: those of the translation functions, the subjects of emails, and the messages and
/// labels of the validation. `lang/fr.json` has a plural under its second text.
fn texts_of(source: &str) -> BTreeSet<String> {
    [
        ("lang::get!(", 0),
        ("__(", 0),
        ("lang::choice!(", 1),
        ("trans_choice(", 1),
        ("subject = ", 0),
        (".message(", 0),
        ("label = ", 0),
        (".reject(", 0),
    ]
    .into_iter()
    .flat_map(|(function, position)| {
        source
            .split(function)
            .skip(1)
            .filter_map(move |arguments| literals(arguments).nth(position))
    })
    .collect()
}

/// The texts between quotes, single in some views.
fn literals(source: &str) -> impl Iterator<Item = String> {
    let mut characters = source.chars();

    std::iter::from_fn(move || {
        let quote = characters.find(|character| ['"', '\''].contains(character))?;
        let mut literal = String::new();
        loop {
            match characters.next()? {
                character if character == quote => return Some(literal),
                '\\' => literal.extend(characters.next()),
                character => literal.push(character),
            }
        }
    })
}

fn placeholders(text: &str) -> BTreeSet<String> {
    text.split(':')
        .skip(1)
        .map(|rest| {
            rest.chars()
                .take_while(|character| character.is_alphanumeric() || *character == '_')
                .collect::<String>()
        })
        .filter(|name| !name.is_empty())
        .collect()
}

#[test]
fn the_search_finds_every_way_to_write_a_text() {
    let source = r#"
        lang::get!("Hello :name", name = "Ann");
        lang::choice!(
            count,
            ":count item",
            ":count items",
        );
        #[validate(required.message("Enter your :attribute."), label = "email address")]
        field.reject("This address is taken.");
        #[mail(subject = "Your \"code\"")]
        {{ __("Welcome") }} {{ trans_choice(count, ":count day", ":count days") }}
        {{ __('Say "hi"') }}
    "#;

    let expected = [
        ":count days",
        ":count items",
        "Enter your :attribute.",
        "Hello :name",
        "Say \"hi\"",
        "This address is taken.",
        "Welcome",
        "Your \"code\"",
        "email address",
    ];
    assert_eq!(texts_of(source), expected.map(str::to_owned).into());
    assert_eq!(
        placeholders("Hello :name, at 10: :count_1."),
        ["count_1", "name"].map(str::to_owned).into()
    );
}

#[test]
fn a_plural_has_several_forms() {
    let plural = serde_json::from_str::<Translation>(r#"{ "one": ":count livre", "other": ":count livres" }"#).unwrap();

    assert_eq!(plural.forms(), [":count livre", ":count livres"]);
}

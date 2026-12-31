use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// The texts that only Laravel's own views use, like the footer of the emails.
const FRAMEWORK_TEXTS: [&str; 1] = ["All rights reserved."];

#[test]
fn every_text_has_a_french_translation() {
    let french = french();
    let missing: Vec<_> = server_texts()
        .into_iter()
        .filter(|text| french.get(text).is_none_or(|translation| translation.trim().is_empty()))
        .collect();
    let empty: Vec<_> = french.iter().filter(|(_, french)| french.trim().is_empty()).collect();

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
        assert_eq!(
            placeholders(&english),
            placeholders(&french),
            "in the French of {english:?}"
        );
    }
}

fn french() -> BTreeMap<String, String> {
    serde_json::from_str(&fs::read_to_string(root().join("lang/fr.json")).unwrap()).unwrap()
}

/// The texts of the Rust code and the views. TypeScript itself refuses a text without a translation in the pages.
fn server_texts() -> BTreeSet<String> {
    let texts = texts_of(&(sources("src", &["rs"]) + &sources("resources/views", &["html"])));
    assert!(texts.contains("Emails work"), "the search for texts finds nothing");

    texts
}

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn sources(directory: &str, extensions: &[&str]) -> String {
    fn read(directory: &Path, extensions: &[&str], sources: &mut String) {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() && !path.ends_with("js/tests") {
                read(&path, extensions, sources);
            } else if path
                .extension()
                .is_some_and(|extension| extensions.iter().any(|wanted| extension == *wanted))
            {
                sources.push_str(&fs::read_to_string(path).unwrap());
            }
        }
    }

    let mut sources = String::new();
    read(&root().join(directory), extensions, &mut sources);
    sources
}

fn is_quoted_in(source: &str, text: &str) -> bool {
    source.contains(&format!("'{text}'")) || source.contains(&format!("{text:?}"))
}

/// The texts given to the translation functions, and the subjects of emails, which Laravel translates.
fn texts_of(source: &str) -> BTreeSet<String> {
    [
        ("lang::get!(", 1),
        ("__(", 1),
        ("lang::choice!(", 2),
        ("trans_choice(", 2),
        ("subject = ", 1),
    ]
    .into_iter()
    .flat_map(|(function, texts)| {
        source
            .split(function)
            .skip(1)
            .flat_map(move |arguments| literals(arguments).take(texts))
    })
    .collect()
}

fn literals(source: &str) -> impl Iterator<Item = String> {
    let mut characters = source.chars();

    std::iter::from_fn(move || {
        characters.find(|character| *character == '"')?;
        let mut literal = String::new();
        loop {
            match characters.next()? {
                '"' => return Some(literal),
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
        #[mail(subject = "Your \"code\"")]
        {{ __("Welcome") }} {{ trans_choice(count, ":count day", ":count days") }}
    "#;

    let expected = [
        ":count day",
        ":count days",
        ":count item",
        ":count items",
        "Hello :name",
        "Welcome",
        "Your \"code\"",
    ];
    assert_eq!(texts_of(source), expected.map(str::to_owned).into());
    assert_eq!(
        placeholders("Hello :name, at 10: :count_1."),
        ["count_1", "name"].map(str::to_owned).into()
    );
}

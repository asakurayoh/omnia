use std::collections::{BTreeMap, HashSet};
use std::fmt::Write as _;
use std::path::Path;
use std::{env, fs};

use pulldown_cmark::{CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd, TextMergeStream, html};

#[path = "src/support/typography.rs"]
mod typography;

const HELP: &str = "docs/help";
const LOCALES: [&str; 2] = ["en", "fr"];
/// The sections of the help index, in their order.
const SECTIONS: [&str; 4] = ["start", "using", "administration", "installation"];

fn main() {
    println!("cargo::rerun-if-changed=database/migrations");
    println!("cargo::rerun-if-changed=database/schema");
    println!("cargo::rerun-if-changed={HELP}");
    println!("cargo::rerun-if-changed=src/support/typography.rs");

    let pages = help_pages();
    let out = env::var("OUT_DIR").unwrap();
    fs::write(Path::new(&out).join("help.rs"), generate(&pages)).unwrap();
    fs::write(Path::new(&out).join("migrations.rs"), migration_names()).unwrap();
}

/// The names of the application's migrations: the framework doesn't give them, and the diagnostics page compares them
/// with those that the database has run.
fn migration_names() -> String {
    let mut names: Vec<String> = fs::read_dir("database/migrations")
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
        .map(|path| path.file_stem().unwrap().to_str().unwrap().to_owned())
        .collect();
    names.sort();

    format!("/// The application's migrations.\nconst MIGRATIONS: &[&str] = &{names:?};\n")
}

/// A help page as written in one language.
struct Source {
    section: String,
    order: u32,
    /// The permissions that let a user read it, any of them; empty when it needs none.
    permissions: Vec<String>,
    /// Readable by signed-out visitors; otherwise a page needs a signed-in user.
    public: bool,
    title: String,
    html: String,
    anchors: HashSet<String>,
    links: Vec<(String, Option<String>)>,
}

/// Reads every help page in both languages, checks they match, and renders them. Any mistake fails the build, so a
/// broken page never ships.
fn help_pages() -> BTreeMap<String, BTreeMap<&'static str, Source>> {
    let mut pages: BTreeMap<String, BTreeMap<&'static str, Source>> = BTreeMap::new();

    for locale in LOCALES {
        for entry in fs::read_dir(Path::new(HELP).join(locale)).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|extension| extension != "md") {
                continue;
            }
            let slug = path.file_stem().unwrap().to_str().unwrap().to_owned();
            let source = parse(&slug, locale, &fs::read_to_string(&path).unwrap())
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            pages.entry(slug).or_default().insert(locale, source);
        }
    }

    for (slug, translations) in &pages {
        for locale in LOCALES {
            let Some(source) = translations.get(locale) else {
                panic!("{HELP}/{locale}/{slug}.md is missing: every help page exists in every language");
            };
            for (target, anchor) in &source.links {
                let Some(linked) = pages.get(target).and_then(|translations| translations.get(locale)) else {
                    panic!("{HELP}/{locale}/{slug}.md links to {target}.md, which is not a help page");
                };
                if source.public && !linked.public {
                    panic!(
                        "{HELP}/{locale}/{slug}.md is public and links to {target}.md, which is not: \
                         signed-out visitors would be sent to sign in"
                    );
                }
                let readable_by_all = linked.permissions.is_empty()
                    || (!source.permissions.is_empty()
                        && source
                            .permissions
                            .iter()
                            .all(|permission| linked.permissions.contains(permission)));
                if !readable_by_all {
                    panic!(
                        "{HELP}/{locale}/{slug}.md links to {target}.md, which needs another permission: \
                         some readers would get a 404"
                    );
                }
                if let Some(anchor) = anchor
                    && !linked.anchors.contains(anchor)
                {
                    panic!("{HELP}/{locale}/{slug}.md links to #{anchor}, which {target}.md has no heading for");
                }
            }
        }
        let [first, second] = LOCALES.map(|locale| &translations[locale]);
        if (&first.section, first.order, &first.permissions, first.public)
            != (&second.section, second.order, &second.permissions, second.public)
        {
            panic!("{slug}.md has a different section, order, permission or public in each language");
        }
    }

    pages
}

fn parse(slug: &str, locale: &str, text: &str) -> Result<Source, String> {
    let rest = text.strip_prefix("---\n").ok_or("starts without front matter")?;
    let (front_matter, markdown) = rest.split_once("\n---\n").ok_or("front matter is not closed")?;

    let (mut section, mut order, mut permissions, mut public) = (None, None, Vec::new(), false);
    for line in front_matter.lines() {
        let (key, value) = line
            .split_once(':')
            .ok_or_else(|| format!("bad front matter line: {line}"))?;
        let value = value.trim().to_owned();
        match key.trim() {
            "section" if SECTIONS.contains(&value.as_str()) => section = Some(value),
            "section" => return Err(format!("unknown section {value}, expected one of {SECTIONS:?}")),
            "order" => order = Some(value.parse().map_err(|_| format!("order {value} is not a number"))?),
            "permission" => permissions = value.split(',').map(|name| name.trim().to_owned()).collect(),
            "public" => {
                public = value
                    .parse()
                    .map_err(|_| format!("public {value} is not true or false"))?
            }
            key => return Err(format!("unknown front matter key {key}")),
        }
    }

    if public && !permissions.is_empty() {
        return Err("is public and needs a permission: a page is one or the other".into());
    }

    let mut title = None;
    let mut anchors = HashSet::new();
    let mut links = Vec::new();
    let mut events: Vec<Event> = Vec::new();
    let mut parser = Parser::new_ext(markdown, Options::ENABLE_TABLES | Options::ENABLE_GFM);

    while let Some(event) = parser.next() {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                let mut inner = Vec::new();
                for event in parser.by_ref() {
                    if matches!(event, Event::End(TagEnd::Heading(_))) {
                        break;
                    }
                    inner.push(event);
                }
                let text = plain_text(&inner);
                if level == HeadingLevel::H1 {
                    if title.replace(text).is_some() {
                        return Err("has more than one title (`# …`)".into());
                    }
                    continue;
                }
                let id = anchor(&text);
                if !anchors.insert(id.clone()) {
                    return Err(format!("has two headings named {text}"));
                }
                events.push(Event::Start(Tag::Heading {
                    level,
                    id: Some(CowStr::from(id)),
                    classes: Vec::new(),
                    attrs: Vec::new(),
                }));
                events.extend(inner);
                events.push(Event::End(TagEnd::Heading(level)));
            }
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                id,
            }) => {
                let dest_url = match help_link(&dest_url)? {
                    Some((target, fragment)) => {
                        let url = match (target.is_empty(), &fragment) {
                            (true, Some(fragment)) => format!("#{fragment}"),
                            (false, Some(fragment)) => format!("/help/{target}#{fragment}"),
                            _ => format!("/help/{target}"),
                        };
                        let target = if target.is_empty() { slug.to_owned() } else { target };
                        links.push((target, fragment));
                        CowStr::from(url)
                    }
                    None => dest_url,
                };
                events.push(Event::Start(Tag::Link {
                    link_type,
                    dest_url,
                    title,
                    id,
                }));
            }
            event => events.push(event),
        }
    }

    if locale == "fr" {
        title = title.map(|title| typography::french(&title));
        events = french_typography(events);
    }

    let mut html = String::new();
    html::push_html(&mut html, events.into_iter());

    Ok(Source {
        section: section.ok_or("has no section")?,
        order: order.ok_or("has no order")?,
        permissions,
        public,
        title: title.ok_or("has no title (`# …`)")?,
        html,
        anchors,
        links,
    })
}

/// Splits a link to another help page (`sign-in.md#anchor`, or `#anchor` on the same page) into its page and anchor.
/// External links stay as they are; a relative link to anything else would break in the application, so it fails.
fn help_link(url: &str) -> Result<Option<(String, Option<String>)>, String> {
    if url.contains("://") || url.starts_with("mailto:") {
        return Ok(None);
    }
    let (path, fragment) = match url.split_once('#') {
        Some((path, fragment)) => (path, Some(fragment.to_owned())),
        None => (url, None),
    };
    match path.strip_suffix(".md") {
        Some(target) if !target.contains('/') => Ok(Some((target.to_owned(), fragment))),
        None if path.is_empty() => Ok(Some((String::new(), fragment))),
        _ => Err(format!(
            "links to {url}: help pages only link to other help pages and to full URLs"
        )),
    }
}

/// Gives a French page its non-breaking spaces, in its text but never in code. Line breaks of the source become
/// spaces first, so one after `«` or before `:` or `»` is made non-breaking too.
fn french_typography(events: Vec<Event>) -> Vec<Event> {
    let events = events.into_iter().map(|event| match event {
        Event::SoftBreak => Event::Text(" ".into()),
        event => event,
    });
    let mut in_code_block = false;

    TextMergeStream::new(events)
        .map(|event| match event {
            Event::Start(Tag::CodeBlock(_)) => {
                in_code_block = true;
                event
            }
            Event::End(TagEnd::CodeBlock) => {
                in_code_block = false;
                event
            }
            Event::Text(text) if !in_code_block => Event::Text(typography::french(&text).into()),
            event => event,
        })
        .collect()
}

fn plain_text(events: &[Event]) -> String {
    events
        .iter()
        .filter_map(|event| match event {
            Event::Text(text) | Event::Code(text) => Some(text.as_ref()),
            _ => None,
        })
        .collect()
}

/// The anchor GitHub gives a heading, so links between pages work both on the repository and in the application.
fn anchor(heading: &str) -> String {
    heading
        .to_lowercase()
        .chars()
        .filter_map(|character| match character {
            ' ' => Some('-'),
            '-' | '_' => Some(character),
            character if character.is_alphanumeric() => Some(character),
            _ => None,
        })
        .collect()
}

fn generate(pages: &BTreeMap<String, BTreeMap<&'static str, Source>>) -> String {
    let mut ordered: Vec<_> = pages.iter().collect();
    ordered.sort_by_key(|(slug, translations)| {
        let source = &translations["en"];
        let section = SECTIONS.iter().position(|section| *section == source.section);
        (section, source.order, slug.as_str())
    });

    let mut code = format!("pub static SECTIONS: &[&str] = &{SECTIONS:?};\n\npub static PAGES: &[Page] = &[\n");
    for (slug, translations) in ordered {
        let source = &translations["en"];
        let _ = writeln!(
            code,
            "    Page {{ slug: {slug:?}, section: {:?}, permissions: &{:?}, public: {:?}, \
             en: Content {{ title: {:?}, html: {:?} }}, fr: Content {{ title: {:?}, html: {:?} }} }},",
            source.section,
            source.permissions,
            source.public,
            source.title,
            source.html,
            translations["fr"].title,
            translations["fr"].html,
        );
    }
    code.push_str("];\n");
    code
}

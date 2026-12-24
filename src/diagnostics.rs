//! The diagnostics page. It shows what stops Omnia from working, so it uses none of it: no session, database, built
//! asset, JavaScript, nor file beside the binary, which holds its view (see `docs/setup.md#diagnostics`).

use laravel::http::header::CACHE_CONTROL;
use laravel::prelude::*;
use laravel::view::Html;
use laravel::view::minijinja::{Environment, context};
use serde::Serialize;

use crate::actions::diagnostics::{Check, Problem, Report, State};
use crate::models::Locale;
use crate::support::typography::french;

pub const PATH: &str = "/setup/diagnostics";

const VIEW: &str = include_str!("../resources/views/diagnostics.html");

/// Where the installation is, as far as the page can tell.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    BeforeSetup,
    /// The database, which knows whether setup is done, doesn't answer.
    Unknown,
    Installed,
}

/// The language of the page: the one its toggle chose, if any, else the browser's.
#[derive(Clone, Copy)]
pub struct Language {
    locale: Locale,
    chosen: bool,
}

/// What to do about a problem: a sentence, then maybe a command or a setting to copy.
#[derive(Serialize)]
struct Step {
    text: String,
    code: Option<String>,
}

#[derive(Serialize)]
struct Line {
    name: &'static str,
    /// `correct`, `problem` or `unchecked`, which picks the icon.
    state: &'static str,
    /// The state for screen readers, which don't see the icon.
    state_name: &'static str,
    message: Option<String>,
    steps: Vec<Step>,
}

impl Language {
    pub fn of(request: &Request) -> Self {
        let query = request.uri().query().unwrap_or_default();
        let chosen = url::form_urlencoded::parse(query.as_bytes())
            .filter(|(name, _)| name == "lang")
            .find_map(|(_, value)| locale(&value));

        Self {
            locale: chosen
                .or_else(|| preferred(request.header("accept-language")?))
                .unwrap_or_default(),
            chosen: chosen.is_some(),
        }
    }

    /// `path`, keeping the language that the toggle chose.
    pub fn link(self, path: &str) -> String {
        if self.chosen {
            format!("{path}?lang={}", code(self.locale))
        } else {
            path.to_owned()
        }
    }

    fn pick(self, en: &'static str, fr: &'static str) -> &'static str {
        match self.locale {
            Locale::En => en,
            Locale::Fr => fr,
        }
    }

    /// Like [`Self::pick`], for sentences: the French ones get their non-breaking spaces.
    fn say(self, en: &str, fr: &str) -> String {
        match self.locale {
            Locale::En => en.to_owned(),
            Locale::Fr => french(fr),
        }
    }
}

fn code(locale: Locale) -> &'static str {
    match locale {
        Locale::En => "en",
        Locale::Fr => "fr",
    }
}

/// The language of a tag such as `fr-CA`, if Omnia speaks it.
fn locale(tag: &str) -> Option<Locale> {
    match tag.trim().split('-').next()?.to_ascii_lowercase().as_str() {
        "en" => Some(Locale::En),
        "fr" => Some(Locale::Fr),
        _ => None,
    }
}

/// The language that an `Accept-Language` header prefers among Omnia's.
fn preferred(header: &str) -> Option<Locale> {
    let mut preferred: Option<(Locale, f32)> = None;
    for item in header.split(',') {
        let (tag, quality) = item.split_once(";q=").unwrap_or((item, "1"));
        let quality = quality.trim().parse().unwrap_or(0.0);
        if let Some(locale) = locale(tag)
            && quality > preferred.map_or(0.0, |(_, best)| best)
        {
            preferred = Some((locale, quality));
        }
    }

    preferred.map(|(locale, _)| locale)
}

/// The page that shows `report`.
pub fn page(report: &Report, stage: Stage, language: Language) -> laravel::Result<Response> {
    let app = &laravel::config().app.name;
    let problems = report.problems();
    let say = |en: &str, fr: &str| language.say(en, fr);

    let title = if problems == 0 {
        say(&format!("{app} is ready"), &format!("{app} est prêt"))
    } else {
        say(
            &format!("{app} isn’t ready yet"),
            &format!("{app} n’est pas encore prêt"),
        )
    };
    let before_setup = stage == Stage::BeforeSetup;
    let summary = match problems {
        0 => say("Everything is correct.", "Tout est correct."),
        1 if before_setup => say(
            "1 problem to fix before setup.",
            "1 problème à corriger avant la configuration.",
        ),
        1 => say("1 problem to fix.", "1 problème à corriger."),
        _ if before_setup => say(
            &format!("{problems} problems to fix before setup."),
            &format!("{problems} problèmes à corriger avant la configuration."),
        ),
        _ => say(
            &format!("{problems} problems to fix."),
            &format!("{problems} problèmes à corriger."),
        ),
    };
    let (button, link, icon) = if stage == Stage::Installed {
        (
            say(&format!("Back to {app}"), &format!("Retour à {app}")),
            "/".to_owned(),
            "",
        )
    } else if problems == 0 {
        (
            say("Continue to setup", "Passer à la configuration"),
            "/setup".to_owned(),
            "arrow",
        )
    } else {
        (
            say("Check again", "Vérifier de nouveau"),
            language.link("/setup"),
            "again",
        )
    };
    let lines: Vec<Line> = report
        .checks()
        .iter()
        .map(|(check, state)| line(*check, *state, language))
        .collect();

    let html = Environment::new()
        .render_named_str(
            "diagnostics.html",
            VIEW,
            context! {
                lang => code(language.locale),
                path => PATH,
                eyebrow => language.pick("Diagnostics", "Diagnostic"),
                language_label => language.pick("Language", "Langue"),
                title, summary, lines, button, link, icon,
            },
        )
        .map_err(laravel::Error::from)?;

    Ok(Html::raw(html).into_response().with_header(CACHE_CONTROL, "no-store"))
}

fn line(check: Check, state: State, language: Language) -> Line {
    let name = name(check, language);

    match state {
        State::Correct => Line {
            name,
            state: "correct",
            state_name: language.pick("Correct", "Correct"),
            message: None,
            steps: Vec::new(),
        },
        State::Problem(problem) => {
            let (message, steps) = explain(problem, language);

            Line {
                name,
                state: "problem",
                state_name: language.pick("Problem", "Problème"),
                message: Some(message),
                steps,
            }
        }
        State::Needs(check) => Line {
            name,
            state: "unchecked",
            state_name: language.pick("Not checked", "Non vérifié"),
            message: Some(needs(check, language)),
            steps: Vec::new(),
        },
    }
}

fn name(check: Check, language: Language) -> &'static str {
    match check {
        Check::EncryptionKey => language.pick("Encryption key", "Clé de chiffrement"),
        Check::Database => language.pick("Database", "Base de données"),
        Check::Tables => language.pick("Database tables", "Tables de la base de données"),
        Check::Secrets => language.pick("Saved secrets", "Secrets enregistrés"),
        Check::Interface => language.pick("Interface files", "Fichiers de l’interface"),
        Check::Images => language.pick("Image storage", "Stockage des images"),
        Check::SessionsAndCache => language.pick("Sessions and cache", "Sessions et cache"),
        Check::Address => language.pick("Public address", "Adresse publique"),
        Check::SignIn => language.pick("A way to sign in", "Un moyen de se connecter"),
    }
}

fn needs(check: Check, language: Language) -> String {
    match check {
        Check::EncryptionKey => language.say(
            "Not checked: it needs the encryption key.",
            "Non vérifié : il faut d’abord la clé de chiffrement.",
        ),
        Check::Tables => language.say(
            "Not checked: it needs the database tables.",
            "Non vérifié : il faut d’abord les tables de la base de données.",
        ),
        _ => language.say(
            "Not checked: it needs the database.",
            "Non vérifié : il faut d’abord la base de données.",
        ),
    }
}

/// What is wrong, then what to do. Neither ever holds a value of the installation: anyone may read the page.
fn explain(problem: Problem, language: Language) -> (String, Vec<Step>) {
    let say = |en: &str, fr: &str| language.say(en, fr);
    let step = |en: &str, fr: &str| Step {
        text: language.say(en, fr),
        code: None,
    };
    let copy = |en: &str, fr: &str, code: &str| Step {
        text: language.say(en, fr),
        code: Some(code.to_owned()),
    };
    let new_key = || {
        vec![
            copy(
                "Generate a key, in Omnia’s folder on the server:",
                "Générez une clé, dans le dossier d’Omnia sur le serveur :",
                "./omnia key:generate --show",
            ),
            copy(
                "Put it in the .env file, then restart Omnia:",
                "Inscrivez-la dans le fichier .env, puis redémarrez Omnia :",
                "APP_KEY=base64:…",
            ),
        ]
    };
    let migrate = |en: &str, fr: &str| vec![copy(en, fr, "sudo -u omnia ./omnia migrate --force")];

    match problem {
        Problem::MissingKey => (
            say("There is no encryption key.", "Il n’y a pas de clé de chiffrement."),
            new_key(),
        ),
        Problem::InvalidKey => (
            say(
                "The encryption key isn’t complete, or isn’t a key.",
                "La clé de chiffrement est incomplète, ou n’en est pas une.",
            ),
            new_key(),
        ),
        Problem::InvalidPreviousKey => (
            say(
                "One of the previous encryption keys isn’t valid.",
                "Une des anciennes clés de chiffrement n’est pas valide.",
            ),
            vec![step(
                "Correct APP_PREVIOUS_KEYS in the .env file, then restart Omnia.",
                "Corrigez APP_PREVIOUS_KEYS dans le fichier .env, puis redémarrez Omnia.",
            )],
        ),
        Problem::DatabaseUnreachable => (
            say(
                "Omnia can’t reach the database server.",
                "Omnia n’arrive pas à joindre le serveur de base de données.",
            ),
            vec![
                copy(
                    "Start PostgreSQL, if it’s stopped:",
                    "Démarrez PostgreSQL, s’il est arrêté :",
                    "sudo systemctl start postgresql",
                ),
                step(
                    "If it runs, correct the server and the port of DATABASE_URL in the .env file, then restart Omnia.",
                    "S’il tourne, corrigez le serveur et le port de DATABASE_URL dans le fichier .env, puis redémarrez Omnia.",
                ),
            ],
        ),
        Problem::DatabaseRefused => (
            say(
                "The database refuses Omnia’s user or password.",
                "La base de données refuse l’utilisateur ou le mot de passe d’Omnia.",
            ),
            vec![copy(
                "Correct them in the .env file, then restart Omnia:",
                "Corrigez-les dans le fichier .env, puis redémarrez Omnia :",
                &language.say(
                    "DATABASE_URL=postgres://user:password@server:5432/database",
                    "DATABASE_URL=postgres://utilisateur:motdepasse@serveur:5432/base",
                ),
            )],
        ),
        Problem::DatabaseMissing => (
            say("The database doesn’t exist.", "La base de données n’existe pas."),
            vec![
                copy(
                    "Create it, with the names of your user and of your database:",
                    "Créez-la, avec les noms de votre utilisateur et de votre base de données :",
                    "sudo -u postgres createdb --owner=omnia omnia",
                ),
                step(
                    "If it has another name, correct DATABASE_URL in the .env file, then restart Omnia.",
                    "Si elle porte un autre nom, corrigez DATABASE_URL dans le fichier .env, puis redémarrez Omnia.",
                ),
            ],
        ),
        Problem::DatabaseTooOld => (
            say("PostgreSQL is too old.", "PostgreSQL est trop ancien."),
            vec![step(
                "Upgrade it to version 18 or later.",
                "Mettez-le à niveau vers la version 18 ou une version plus récente.",
            )],
        ),
        Problem::DatabaseFailed => (
            say(
                "The database answers with an error.",
                "La base de données répond par une erreur.",
            ),
            vec![copy(
                "Read the error in Omnia’s logs, for example:",
                "Lisez l’erreur dans les journaux d’Omnia, par exemple :",
                "sudo journalctl -u omnia --since today",
            )],
        ),
        Problem::TablesMissing => (
            say(
                "The tables aren’t created yet.",
                "Les tables ne sont pas encore créées.",
            ),
            migrate(
                "Create them, in Omnia’s folder on the server:",
                "Créez-les, dans le dossier d’Omnia sur le serveur :",
            ),
        ),
        Problem::TablesOutdated => (
            say("The tables aren’t up to date.", "Les tables ne sont pas à jour."),
            migrate(
                "Update them, in Omnia’s folder on the server:",
                "Mettez-les à jour, dans le dossier d’Omnia sur le serveur :",
            ),
        ),
        Problem::UnreadableSecrets { setup_token, google } => {
            let mut steps = vec![step(
                "Put the old key in APP_PREVIOUS_KEYS, in the .env file, then restart Omnia.",
                "Inscrivez l’ancienne clé dans APP_PREVIOUS_KEYS, dans le fichier .env, puis redémarrez Omnia.",
            )];
            if setup_token {
                steps.push(copy(
                    "If the key is lost, replace the setup token:",
                    "Si la clé est perdue, remplacez le jeton de configuration :",
                    "sudo -u omnia ./omnia setup:token --regenerate",
                ));
            }
            if google {
                steps.push(copy(
                    "If the key is lost, erase the Google client, to enter it again:",
                    "Si la clé est perdue, effacez le client Google, pour le saisir de nouveau :",
                    "sudo -u omnia ./omnia google:disable --force",
                ));
            }

            (
                say(
                    "The encryption key changed: Omnia can’t read the secrets it saved.",
                    "La clé de chiffrement a changé : Omnia n’arrive plus à lire les secrets enregistrés.",
                ),
                steps,
            )
        }
        Problem::InterfaceMissing => (
            say(
                "The files of the interface are missing.",
                "Les fichiers de l’interface sont absents.",
            ),
            vec![
                copy(
                    "Build them, in the source code:",
                    "Construisez-les, dans le code source :",
                    "npm ci && npm run build",
                ),
                step(
                    "Copy the public/ folder into Omnia’s folder on the server, then restart Omnia.",
                    "Copiez le dossier public/ dans le dossier d’Omnia sur le serveur, puis redémarrez Omnia.",
                ),
            ],
        ),
        Problem::ImagesNotWritable => (
            say(
                "Omnia can’t write in its storage folder.",
                "Omnia n’arrive pas à écrire dans son dossier de stockage.",
            ),
            vec![copy(
                "Give the folder to the user Omnia runs as:",
                "Donnez le dossier à l’utilisateur d’Omnia :",
                "sudo chown -R omnia: /opt/omnia/storage",
            )],
        ),
        Problem::VolatileStores { sessions, cache } => {
            let settings: Vec<&str> = [(sessions, "SESSION_DRIVER=database"), (cache, "CACHE_STORE=database")]
                .into_iter()
                .filter_map(|(wrong, setting)| wrong.then_some(setting))
                .collect();
            let message = match (sessions, cache) {
                (true, true) => say(
                    "The sessions and the cache aren’t kept in the database.",
                    "Les sessions et le cache ne sont pas conservés dans la base de données.",
                ),
                (true, false) => say(
                    "The sessions aren’t kept in the database.",
                    "Les sessions ne sont pas conservées dans la base de données.",
                ),
                _ => say(
                    "The cache isn’t kept in the database: sign-in codes are lost at each restart.",
                    "Le cache n’est pas conservé dans la base de données : les codes de connexion se perdent à chaque redémarrage.",
                ),
            };

            (
                message,
                vec![copy(
                    "Put this in the .env file, then restart Omnia:",
                    "Inscrivez ceci dans le fichier .env, puis redémarrez Omnia :",
                    &settings.join("\n"),
                )],
            )
        }
        Problem::WrongAddress => (
            say(
                "This page’s address isn’t the one in Omnia’s settings.",
                "L’adresse de cette page n’est pas celle des réglages d’Omnia.",
            ),
            vec![
                step(
                    "If this is the right address, put it in APP_URL, in the .env file, then restart Omnia.",
                    "Si c’est la bonne adresse, inscrivez-la dans APP_URL, dans le fichier .env, puis redémarrez Omnia.",
                ),
                step(
                    "Otherwise, open Omnia at its public address.",
                    "Sinon, ouvrez Omnia à son adresse publique.",
                ),
            ],
        ),
        Problem::LostHttps => (
            say(
                "Omnia’s address starts with https, but this page reached it without.",
                "L’adresse d’Omnia commence par https, mais cette page lui est parvenue sans.",
            ),
            vec![
                step(
                    "If your browser shows http, open the page with https.",
                    "Si votre navigateur affiche http, ouvrez la page avec https.",
                ),
                copy(
                    "Otherwise, put the address of your reverse proxy in the .env file, then restart Omnia:",
                    "Sinon, inscrivez l’adresse de votre proxy inverse dans le fichier .env, puis redémarrez Omnia :",
                    "TRUSTED_PROXIES=127.0.0.1",
                ),
            ],
        ),
        Problem::NoSignIn => (
            say(
                "Nobody could sign in: Omnia can’t send emails, and Google sign-in isn’t set up.",
                "Personne ne pourrait se connecter : Omnia ne peut pas envoyer de courriels, et la connexion Google n’est pas configurée.",
            ),
            vec![
                copy(
                    "Set up email in the .env file, then restart Omnia:",
                    "Configurez les courriels dans le fichier .env, puis redémarrez Omnia :",
                    "MAIL_MAILER=resend\nRESEND_API_KEY=re_…\nMAIL_FROM_ADDRESS=omnia@example.com",
                ),
                copy(
                    "Or set up Google sign-in:",
                    "Ou configurez la connexion Google :",
                    "sudo -u omnia ./omnia google:configure",
                ),
            ],
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::preferred;
    use crate::models::Locale;

    #[test]
    fn the_browser_picks_the_first_language() {
        assert_eq!(preferred("fr-CA,fr;q=0.9,en;q=0.8"), Some(Locale::Fr));
        assert_eq!(preferred("de,en-US;q=0.7,fr;q=0.3"), Some(Locale::En));
        assert_eq!(preferred("de, *;q=0.5"), None);
    }
}

use laravel::config::app::Environment;
use laravel::config::{Config, Section};
use url::Url;

/// The dev toolbar: shortcuts for testing the application quickly (see `docs/dev-toolbar.md`).
#[derive(Clone, Debug, Section)]
pub struct DevToolbar {
    /// Turns the toolbar on in the test suite, whose `APP_ENV` must stay `testing`. Ignored anywhere else.
    #[env("DEV_TOOLBAR_IN_TESTS", default = false)]
    pub in_tests: bool,
    /// The project's address, which DDEV sets in its web container. Mailpit is on another port of the same host.
    #[env("DDEV_PRIMARY_URL")]
    pub ddev_url: Option<String>,
}

impl DevToolbar {
    /// Whether the toolbar and its routes exist: always in the local environment, never on a server.
    pub fn enabled(config: &Config) -> bool {
        config.section::<Self>().enabled_in(&config.app.env)
    }

    /// Where to read the emails the application sends, when they go to DDEV's Mailpit.
    pub fn mailpit_url(config: &Config) -> Option<String> {
        if config.mail.default != "mailpit" {
            return None;
        }

        config.section::<Self>().mailpit_beside_the_app()
    }

    /// Mailpit's ports are DDEV's defaults, which `ddev describe` shows.
    fn mailpit_beside_the_app(&self) -> Option<String> {
        let mut url: Url = self.ddev_url.as_ref()?.parse().ok()?;
        let port = if url.scheme() == "https" { 8026 } else { 8025 };
        url.set_port(Some(port)).ok()?;

        Some(url.into())
    }

    fn enabled_in(&self, environment: &Environment) -> bool {
        match environment {
            Environment::Local => true,
            Environment::Testing => self.in_tests,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use laravel::config::app::Environment;

    use super::DevToolbar;

    fn toolbar(in_tests: bool) -> DevToolbar {
        DevToolbar {
            in_tests,
            ddev_url: None,
        }
    }

    fn mailpit(ddev_url: &str) -> Option<String> {
        DevToolbar {
            in_tests: false,
            ddev_url: Some(ddev_url.to_owned()),
        }
        .mailpit_beside_the_app()
    }

    #[test]
    fn mailpit_is_on_another_port_of_the_projects_address() {
        assert_eq!(
            mailpit("https://omnia-logs.ddev.site").as_deref(),
            Some("https://omnia-logs.ddev.site:8026/")
        );
        assert_eq!(
            mailpit("http://omnia.ddev.site:8080").as_deref(),
            Some("http://omnia.ddev.site:8025/")
        );
        assert_eq!(toolbar(false).mailpit_beside_the_app(), None);
    }

    #[test]
    fn the_toolbar_is_always_on_locally() {
        assert!(toolbar(false).enabled_in(&Environment::Local));
    }

    #[test]
    fn the_toolbar_is_never_on_a_server() {
        let forced = toolbar(true);

        assert!(!forced.enabled_in(&Environment::Production));
        assert!(!forced.enabled_in(&Environment::Staging));
        assert!(!forced.enabled_in(&Environment::Other("preview".into())));
    }

    #[test]
    fn tests_turn_the_toolbar_on() {
        assert!(!toolbar(false).enabled_in(&Environment::Testing));
        assert!(toolbar(true).enabled_in(&Environment::Testing));
    }
}

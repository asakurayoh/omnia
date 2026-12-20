use laravel::config::app::Environment;
use laravel::config::{Config, Section};

/// The dev toolbar: shortcuts for testing the application quickly (see `docs/dev-toolbar.md`).
#[derive(Clone, Debug, Section)]
pub struct DevToolbar {
    /// Turns the toolbar on in the test suite, whose `APP_ENV` must stay `testing`. Ignored anywhere else.
    #[env("DEV_TOOLBAR_IN_TESTS", default = false)]
    pub in_tests: bool,
}

impl DevToolbar {
    /// Whether the toolbar and its routes exist: always in the local environment, never on a server.
    pub fn enabled(config: &Config) -> bool {
        config.section::<Self>().enabled_in(&config.app.env)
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

    #[test]
    fn the_toolbar_is_always_on_locally() {
        assert!(DevToolbar { in_tests: false }.enabled_in(&Environment::Local));
    }

    #[test]
    fn the_toolbar_is_never_on_a_server() {
        let forced = DevToolbar { in_tests: true };

        assert!(!forced.enabled_in(&Environment::Production));
        assert!(!forced.enabled_in(&Environment::Staging));
        assert!(!forced.enabled_in(&Environment::Other("preview".into())));
    }

    #[test]
    fn tests_turn_the_toolbar_on() {
        assert!(!DevToolbar { in_tests: false }.enabled_in(&Environment::Testing));
        assert!(DevToolbar { in_tests: true }.enabled_in(&Environment::Testing));
    }
}

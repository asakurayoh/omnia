/// Whether emails actually reach people, so sign-in codes can be offered.
pub fn delivers() -> bool {
    let config = laravel::config();

    delivers_with(&config.mail.default, config.app.env.is_production())
}

/// In production, the `log` mailer only writes emails to the logs, so codes would never arrive; everywhere else,
/// reading them in the logs is the point.
fn delivers_with(mailer: &str, production: bool) -> bool {
    mailer != "log" || !production
}

#[cfg(test)]
mod tests {
    use super::delivers_with;

    #[test]
    fn the_log_mailer_does_not_deliver_in_production() {
        assert!(!delivers_with("log", true));
    }

    #[test]
    fn a_real_mailer_delivers_in_production() {
        assert!(delivers_with("resend", true));
    }

    #[test]
    fn the_log_mailer_is_enough_outside_production() {
        assert!(delivers_with("log", false));
    }
}

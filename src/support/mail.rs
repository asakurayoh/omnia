/// Whether emails actually reach people. In production, the `log` mailer only writes them to the logs, so sign-in
/// codes would never arrive; everywhere else, reading them in the logs is the point.
pub fn delivers() -> bool {
    let config = laravel::config();

    config.mail.default != "log" || !config.app.env.is_production()
}

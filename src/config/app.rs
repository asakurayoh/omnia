use laravel::config::Config;
use laravel::mail::Address;

/// Omnia has the same name everywhere: `APP_NAME` and `MAIL_FROM_NAME` don't change it.
pub fn name_omnia(config: &mut Config) {
    config.app.name = "Omnia".into();
    config.mail.from = Address::new(config.mail.from.email()).with_name("Omnia");
}

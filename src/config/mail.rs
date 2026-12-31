use laravel::config::mail::{Mail, MailerConfig};
use laravel::config::{self, Env, Section};

#[derive(Debug, Clone, Section)]
pub struct Mailpit {
    /// Where Mailpit's HTTP API answers. DDEV runs Mailpit in the web container.
    #[env("MAILPIT_URL", default = "http://localhost:8025")]
    pub url: String,
}

#[config::section]
fn mail(env: &Env) -> Mail {
    let mut mail = Mail::from_env(env);

    mail.add_mailer("mailpit", MailerConfig::custom("mailpit"));

    mail
}

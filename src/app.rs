use std::time::Duration;

use laravel::config::mail::MailerConfig;
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};
use spatie_permission::Role;

use crate::config::dev_toolbar::DevToolbar;
use crate::config::proxies::Proxies;
use crate::http::middleware::HandleInertiaRequests;
use crate::models::{ItemType, ItemTypeProperty, Setting, User};
use crate::routes;
use crate::support::mailpit::MailpitTransport;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_config(|config, _| {
            config.mail.add_mailer("mailpit", MailerConfig::custom("mailpit"));
            // Never turn away a person who autofills the form and submits at once, or comes back to a tab left open.
            let honeypot = config.section_mut::<spatie_honeypot::Config>();
            honeypot.minimum_age = Duration::ZERO;
            honeypot.maximum_age = Duration::from_secs(24 * 60 * 60);
        })
        .with_services(|app| {
            app.mail().extend("mailpit", async |_, _| Ok(MailpitTransport));
        })
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_providers(|providers| {
            providers.add(spatie_sluggable::service_provider());
            providers.add(spatie_permission::service_provider::<User, Role>());
            providers.add(spatie_honeypot::service_provider());
            providers.add(spatie_activitylog::service_provider());
        })
        .with_events(|events, _| {
            spatie_activitylog::observe::<ItemType>(events);
            spatie_activitylog::observe::<ItemTypeProperty>(events);
            spatie_activitylog::observe::<Setting>(events);
            spatie_activitylog::observe::<User>(events);
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, config| {
            routing.web(routes::web::routes).health("/up");

            if DevToolbar::enabled(config) {
                routing.web(routes::dev::routes);
            }
        })
        .with_middleware(|middleware, config| {
            let proxies: Vec<&str> = config
                .section::<Proxies>()
                .trusted
                .iter()
                .map(|proxy| proxy.trim())
                .filter(|proxy| !proxy.is_empty())
                .collect();
            if !proxies.is_empty() {
                middleware.trust_proxies(proxies);
            }

            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}

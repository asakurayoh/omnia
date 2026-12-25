use std::time::Duration;

use laravel::config::mail::MailerConfig;
use laravel::foundation::ApplicationBuilder;
use laravel::http::layer;
use laravel::http::middleware::{ConvertEmptyStringsToNull, SecurityHeaders, TrimStrings};
use laravel::{Application, inertia, model};
use spatie_permission::Role;
use tower_http::compression::CompressionLayer;

use crate::config::dev_toolbar::DevToolbar;
use crate::config::proxies::Proxies;
use crate::http::middleware::{
    HandleInertiaRequests, keep_built_assets, remember_dev_toolbar_choice, show_diagnostics,
};
use crate::models::{
    Entity, EntityType, EntityTypeProperty, Item, ItemType, ItemTypeProperty, Setting, SharedProperty, User,
};
use crate::routes;
use crate::support::mailpit::MailpitTransport;

laravel::db::migrations!(fn migrations = "database/migrations");

/// The application's name, whatever `APP_NAME` says. The configuration has it too, for the framework's mail views.
pub const NAME: &str = "Omnia";

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_config(|config, env| {
            // The session cookie and the cache prefix don't follow: they keep the framework's "laravel", or an
            // APP_NAME left in .env, since renaming the cookie would sign every user out.
            config.app.name = NAME.to_owned();
            if env.get::<String>("MAIL_FROM_NAME").is_none_or(|name| name.is_empty()) {
                config.mail.from = config.mail.from.clone().with_name(NAME);
            }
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
            spatie_activitylog::observe::<Entity>(events);
            spatie_activitylog::observe::<EntityType>(events);
            spatie_activitylog::observe::<EntityTypeProperty>(events);
            spatie_activitylog::observe::<Item>(events);
            spatie_activitylog::observe::<ItemType>(events);
            spatie_activitylog::observe::<ItemTypeProperty>(events);
            spatie_activitylog::observe::<Setting>(events);
            spatie_activitylog::observe::<SharedProperty>(events);
            spatie_activitylog::observe::<User>(events);
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, config| {
            routing
                .web(routes::web::routes)
                .routes(routes::installation::routes)
                .routes(routes::mcp::routes)
                .health("/up");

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

            // The prefixes and suffixes of a header and of a layout keep their spaces, which decide where two values
            // are joined.
            let affixes = [
                "header.*.prefix",
                "header.*.suffix",
                "layout.fields.*.prefix",
                "layout.fields.*.suffix",
            ];
            middleware.replace(TrimStrings::except(affixes));
            middleware.replace(ConvertEmptyStringsToNull::except(affixes));

            // Before TrustHosts, which refuses the addresses other than APP_URL's: the page must say so instead. Only
            // SecurityHeaders comes first, so that the page has them too.
            middleware.remove::<SecurityHeaders>();
            middleware.prepend(show_diagnostics);
            middleware.prepend(SecurityHeaders);

            middleware.append(layer(CompressionLayer::new()));
            middleware.append(keep_built_assets);

            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
                web.append(remember_dev_toolbar_choice);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}

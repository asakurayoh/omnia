use laravel::foundation::ApplicationBuilder;
use laravel::time::ToSpan;
use laravel::{Application, inertia};
use tenancy::TenancyServiceProvider;

use crate::config::app::name_omnia;
use crate::config::mail::Mailpit;
use crate::config::proxies::Proxies;
use crate::config::session::limit_sessions;
use crate::config::tenancy::protect_spaces;
use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::Space;
use crate::routes;
use crate::support::mailpit::MailpitTransport;
use crate::support::users::Users;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_config(|config, _| {
            name_omnia(config);
            limit_sessions(config);
            protect_spaces(config);
        })
        .with_providers(|providers| {
            providers.add(TenancyServiceProvider::<Space>::new());
        })
        .with_services(|app| {
            app.mail().extend("mailpit", async |app, _mailer| {
                let url = app.config().section::<Mailpit>().url.clone();

                Ok(MailpitTransport { url })
            });
        })
        .with_auth(|auth, _| {
            auth.session::<Users>().remember_for(30.days());
        })
        .with_routing(|routing, config| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");

            if config.app.env.is_local() {
                routing.web(routes::dev::routes);
            }
        })
        .with_middleware(|middleware, config| {
            middleware.trust_proxies(&config.section::<Proxies>().trusted);
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}

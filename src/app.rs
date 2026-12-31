use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};
use tenancy::TenancyServiceProvider;

use crate::config::app::name_omnia;
use crate::config::mail::Mailpit;
use crate::config::proxies::Proxies;
use crate::config::tenancy::protect_spaces;
use crate::http::middleware::{HandleInertiaRequests, example_middleware, refuse_indexing};
use crate::models::{Space, User};
use crate::routes;
use crate::support::mailpit::MailpitTransport;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_config(|config, _| {
            name_omnia(config);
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
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, config| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .routes(routes::files::routes)
                .health("/up");

            if config.app.env.is_local() {
                routing.web(routes::dev::routes);
            }
        })
        .with_middleware(|middleware, config| {
            middleware.trust_proxies(&config.section::<Proxies>().trusted);
            // First, so that the responses of the other middleware have the header too...
            middleware.prepend(refuse_indexing);
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}

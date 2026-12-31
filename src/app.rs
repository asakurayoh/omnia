use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::CacheHeaders;
use laravel::prelude::*;
use laravel::{Application, inertia};
use tenancy::TenancyServiceProvider;

use crate::actions::sessions::SessionEnded;
use crate::config::app::name_omnia;
use crate::config::logging::keep_local_logs;
use crate::config::mail::Mailpit;
use crate::config::proxies::Proxies;
use crate::config::session::limit_sessions;
use crate::config::tenancy::protect_spaces;
use crate::http::middleware::{HandleInertiaRequests, open_main_site, refuse_indexing};
use crate::models::Space;
use crate::routes;
use crate::support::addresses::SIGN_IN;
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
            keep_local_logs(config);
        })
        .with_providers(|providers| {
            providers.add(TenancyServiceProvider::<Space>::new());
        })
        .with_services(|app| {
            app.instance(Users);
            app.mail().extend("mailpit", async |app, _mailer| {
                let url = app.config().section::<Mailpit>().url.clone();

                Ok(MailpitTransport { url })
            });
        })
        .with_views(|views, config| {
            views.share("has_developer_toolbar", config.app.env.is_local());
        })
        .with_auth(|auth, _| {
            auth.session::<Users>().remember_for(30.days());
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
        .with_errors(|errors, _| {
            errors.render(|_: &SessionEnded, _request, _status| Some(Redirect::to(SIGN_IN.path()).into_response()));
        })
        .with_middleware(|middleware, config| {
            middleware.trust_proxies(&config.section::<Proxies>().trusted);
            // First, so that the responses of the other middleware have the header too...
            middleware.prepend(refuse_indexing);
            middleware.web(|web| {
                // Once signed out, the browser's Back button must not show a page again...
                web.append(CacheHeaders::new().no_store())
                    .append(open_main_site)
                    .append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}

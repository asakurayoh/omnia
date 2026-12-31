use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};
use tenancy::TenancyServiceProvider;

use crate::config::proxies::Proxies;
use crate::config::tenancy::protect_spaces;
use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::{Space, User};
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_config(|config, _| protect_spaces(config))
        .with_providers(|providers| {
            providers.add(TenancyServiceProvider::<Space>::new());
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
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

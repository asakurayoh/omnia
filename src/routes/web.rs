use laravel::auth::{Auth, Authenticate, Authenticated, RedirectIfAuthenticated};
use laravel::http::MiddlewareGroup;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use tenancy::http::IdentifyTenantByPath;

use crate::http::handlers::admin::installation::InstallationForm;
use crate::http::handlers::admin::spaces::SpaceForm;
use crate::http::handlers::{admin, home, setup, sign_in, sign_in_code, sign_out, spaces};
use crate::http::middleware::{enter_space, in_current_language, only_superadmins};
use crate::models::{Space, User};
use crate::support::addresses::{
    self, ADMIN_INSTALLATION, ADMIN_NEW_SPACE, ADMIN_SPACE, ADMIN_SPACE_CLOSURE, ADMIN_SPACES, Address, SIGN_IN,
    SIGN_IN_CODE, SIGN_OUT,
};

pub fn routes(route: &mut Router) {
    route.get("/", home::show).middleware(Authenticate);

    route.get("/setup", setup::create);
    route.post("/setup", setup::store).middleware(Throttle::per_minute(5));

    // A handler has a single route, so the French addresses call it...
    route
        .middleware((in_current_language(addresses::MAIN_SITE), RedirectIfAuthenticated))
        .group(|route| {
            route.get(SIGN_IN.en, sign_in::create);
            route.get(SIGN_IN.fr, async |session: Session| sign_in::create(session).await);
            route.post(SIGN_IN.en, sign_in::store);
            route.post(SIGN_IN.fr, async |request: Request| sign_in::store(request).await);

            route.get(SIGN_IN_CODE.en, sign_in_code::create);
            route.get(SIGN_IN_CODE.fr, async |session: Session| {
                sign_in_code::create(session).await
            });
            route
                .post(SIGN_IN_CODE.en, sign_in_code::store)
                .middleware(limit_codes());
            route
                .post(SIGN_IN_CODE.fr, async |auth: Auth<User>, request: Request| {
                    sign_in_code::store(auth, request).await
                })
                .middleware(limit_codes());
        });
    route.post(SIGN_OUT.en, sign_out::store);
    route.post(SIGN_OUT.fr, async |auth: Auth<User>| sign_out::store(auth).await);

    route
        .middleware((
            Authenticate,
            only_superadmins,
            in_current_language(addresses::MAIN_SITE),
        ))
        .group(administration);

    // `{tenant}` is the address of a space. Every page of a space goes in this group, which opens it...
    route
        .prefix("/{tenant}")
        .middleware(inside_space(addresses::SPACES))
        .group(|route| {
            route.get("/", spaces::show);
        });

    route.fallback(async || laravel::abort(404));
}

fn administration(route: &mut Router) {
    route.get("/admin", async || Redirect::to(ADMIN_SPACES.path()));

    route.get(ADMIN_SPACES.en, admin::spaces::index);
    route.get(ADMIN_SPACES.fr, async || admin::spaces::index().await);
    route.post(ADMIN_SPACES.en, admin::spaces::store);
    route.post(
        ADMIN_SPACES.fr,
        async |user: Authenticated<User>, form: Valid<SpaceForm>| admin::spaces::store(user, form).await,
    );
    route.get(ADMIN_NEW_SPACE.en, admin::spaces::create);
    route.get(ADMIN_NEW_SPACE.fr, async || admin::spaces::create().await);
    route.get(ADMIN_SPACE.en, admin::spaces::edit);
    route.get(ADMIN_SPACE.fr, async |space: Space| admin::spaces::edit(space).await);
    route.put(ADMIN_SPACE.en, admin::spaces::update);
    route.put(
        ADMIN_SPACE.fr,
        async |user: Authenticated<User>, space: Space, form: Valid<SpaceForm>| {
            admin::spaces::update(user, space, form).await
        },
    );

    route.post(ADMIN_SPACE_CLOSURE.en, admin::space_closure::store);
    route.post(
        ADMIN_SPACE_CLOSURE.fr,
        async |user: Authenticated<User>, space: Space| admin::space_closure::store(user, space).await,
    );
    route.delete(ADMIN_SPACE_CLOSURE.en, admin::space_closure::destroy);
    route.delete(
        ADMIN_SPACE_CLOSURE.fr,
        async |user: Authenticated<User>, space: Space| admin::space_closure::destroy(user, space).await,
    );

    route.get(ADMIN_INSTALLATION.en, admin::installation::edit);
    route.get(ADMIN_INSTALLATION.fr, async || admin::installation::edit().await);
    route.put(ADMIN_INSTALLATION.en, admin::installation::update);
    route.put(ADMIN_INSTALLATION.fr, async |form: Valid<InstallationForm>| {
        admin::installation::update(form).await
    });
}

/// What every page of a space goes through. A guest signs in first, so that no answer tells whether the space exists.
pub fn inside_space(pages: &'static [&'static Address]) -> MiddlewareGroup {
    MiddlewareGroup::new()
        .with(Authenticate)
        .with(IdentifyTenantByPath)
        .with(enter_space)
        .with(in_current_language(pages))
}

/// Checking a code is slow on purpose: without a limit, one client could keep the server busy.
fn limit_codes() -> Throttle {
    Throttle::per_minute(20).bucket("sign-in-code")
}

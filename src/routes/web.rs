use laravel::auth::{Auth, Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use tenancy::http::IdentifyTenantByPath;

use crate::http::handlers::{home, setup, sign_in, sign_in_code, sign_out, spaces};
use crate::http::middleware::in_main_language;
use crate::models::User;
use crate::support::addresses::{SIGN_IN, SIGN_IN_CODE, SIGN_OUT};

pub fn routes(route: &mut Router) {
    route.get("/", home::show).middleware(Authenticate);

    route.get("/setup", setup::create);
    route.post("/setup", setup::store).middleware(Throttle::per_minute(5));

    // A handler has a single route, so the French addresses call it...
    route
        .middleware((in_main_language, RedirectIfAuthenticated))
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

    // `{tenant}` is the address of a space. Every page of a space goes in this group, which opens it...
    route
        .prefix("/{tenant}")
        .middleware(IdentifyTenantByPath)
        .group(|route| {
            route.get("/", spaces::show);
        });

    route.fallback(async || laravel::abort(404));
}

/// Checking a code is slow on purpose: without a limit, one client could keep the server busy.
fn limit_codes() -> Throttle {
    Throttle::per_minute(20).bucket("sign-in-code")
}

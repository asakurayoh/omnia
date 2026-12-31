use laravel::auth::{Auth, Authenticate, Authenticated, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use tenancy::http::IdentifyTenantByPath;

use crate::http::handlers::email_links::{FollowLink, Link};
use crate::http::handlers::{
    email_changes, email_confirmations, email_restorations, home, other_sessions, profile, setup, sign_in,
    sign_in_code, sign_out, spaces,
};
use crate::http::middleware::in_main_language;
use crate::models::User;
use crate::support::addresses::{
    CONFIRM_EMAIL, OTHER_SESSIONS, PROFILE, PROFILE_EMAIL, SIGN_IN, SIGN_IN_CODE, SIGN_OUT, UNDO_EMAIL,
};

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

    route.middleware((in_main_language, Authenticate)).group(|route| {
        route.get(PROFILE.en, profile::show);
        route.get(PROFILE.fr, async |user: Authenticated<User>, session: Session| {
            profile::show(user, session).await
        });
        route.put(PROFILE.en, profile::update);
        route.put(
            PROFILE.fr,
            async |user: Authenticated<User>, form: Valid<profile::Profile>| profile::update(user, form).await,
        );

        route.post(PROFILE_EMAIL.en, email_changes::store);
        route.post(
            PROFILE_EMAIL.fr,
            async |user: Authenticated<User>, form: Valid<email_changes::NewEmail>| {
                email_changes::store(user, form).await
            },
        );
        route.delete(PROFILE_EMAIL.en, email_changes::destroy);
        route.delete(PROFILE_EMAIL.fr, async |user: Authenticated<User>| {
            email_changes::destroy(user).await
        });

        route.delete(OTHER_SESSIONS.en, other_sessions::destroy);
        route.delete(OTHER_SESSIONS.fr, async |auth: Auth<User>, request: Request| {
            other_sessions::destroy(auth, request).await
        });
    });

    // The links sent by email work without signing in: their token is enough...
    route.middleware(in_main_language).group(|route| {
        route.get(CONFIRM_EMAIL.en, email_confirmations::create);
        route.get(CONFIRM_EMAIL.fr, async |link: Query<Link>, session: Session| {
            email_confirmations::create(link, session).await
        });
        route.post(CONFIRM_EMAIL.en, email_confirmations::store);
        route.post(
            CONFIRM_EMAIL.fr,
            async |auth: Auth<User>, session: Session, link: Valid<FollowLink>| {
                email_confirmations::store(auth, session, link).await
            },
        );

        route.get(UNDO_EMAIL.en, email_restorations::create);
        route.get(UNDO_EMAIL.fr, async |link: Query<Link>, session: Session| {
            email_restorations::create(link, session).await
        });
        route.post(UNDO_EMAIL.en, email_restorations::store);
        route.post(
            UNDO_EMAIL.fr,
            async |auth: Auth<User>, session: Session, link: Valid<FollowLink>| {
                email_restorations::store(auth, session, link).await
            },
        );
    });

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

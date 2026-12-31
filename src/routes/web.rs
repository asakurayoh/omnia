use laravel::auth::{Auth, Authenticate, Authenticated, RedirectIfAuthenticated};
use laravel::http::MiddlewareGroup;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use tenancy::http::IdentifyTenantByPath;

use crate::http::handlers::admin::installation::InstallationForm;
use crate::http::handlers::admin::space_deletion::Confirmation;
use crate::http::handlers::admin::spaces::SpaceForm;
use crate::http::handlers::email_links::{FollowLink, Link};
use crate::http::handlers::{
    admin, email_changes, email_confirmations, email_restorations, home, other_sessions, profile, setup, sign_in,
    sign_in_code, sign_out, spaces,
};
use crate::http::middleware::{enter_space, in_current_language, only_superadmins};
use crate::models::{Space, User};
use crate::support::addresses::{
    self, ADMIN_INSTALLATION, ADMIN_NEW_SPACE, ADMIN_SPACE, ADMIN_SPACE_CLOSURE, ADMIN_SPACE_DELETION, ADMIN_SPACES,
    Address, CONFIRM_EMAIL, OTHER_SESSIONS, PROFILE, PROFILE_EMAIL, SIGN_IN, SIGN_IN_CODE, SIGN_OUT, UNDO_EMAIL,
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
        .middleware((in_current_language(addresses::MAIN_SITE), Authenticate))
        .group(|route| {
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
    route
        .middleware(in_current_language(addresses::MAIN_SITE))
        .group(|route| {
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

    route.post(ADMIN_SPACE_DELETION.en, admin::space_deletion::store);
    route.post(
        ADMIN_SPACE_DELETION.fr,
        async |user: Authenticated<User>, space: Space, form: Valid<Confirmation>| {
            admin::space_deletion::store(user, space, form).await
        },
    );
    route.delete(ADMIN_SPACE_DELETION.en, admin::space_deletion::destroy);
    route.delete(
        ADMIN_SPACE_DELETION.fr,
        async |user: Authenticated<User>, space: Space| admin::space_deletion::destroy(user, space).await,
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

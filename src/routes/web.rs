use laravel::auth::{Auth, Authenticate, Authenticated, RedirectIfAuthenticated};
use laravel::http::MiddlewareGroup;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use tenancy::http::IdentifyTenantByPath;
use tenancy::prelude::*;

use crate::http::handlers::admin::first_manager::FirstManager;
use crate::http::handlers::admin::installation::InstallationForm;
use crate::http::handlers::admin::manager_requests::RequestParams;
use crate::http::handlers::admin::space_deletion::Confirmation;
use crate::http::handlers::admin::spaces::SpaceForm;
use crate::http::handlers::agreements::AgreementParams;
use crate::http::handlers::email_links::{FollowLink, Link};
use crate::http::handlers::field_order::NewFieldOrder;
use crate::http::handlers::fields::{FieldForm, FieldParams};
use crate::http::handlers::item_type_order::NewOrder;
use crate::http::handlers::item_types::{ItemTypeForm, ItemTypeParams};
use crate::http::handlers::member_requests::NewRequest;
use crate::http::handlers::members::{MemberParams, NewRole};
use crate::http::handlers::missing_shared_fields::SharedFieldChoice;
use crate::http::handlers::shared_fields::{NamedTypes, SharedFieldParams};
use crate::http::handlers::space_invitations::{InvitationParams, NewInvitation};
use crate::http::handlers::space_language::LanguageForm;
use crate::http::handlers::space_settings::SettingsForm;
use crate::http::handlers::{
    admin, agreements, departure, email_changes, email_confirmations, email_restorations, field_order, field_sharing,
    fields, home, invitation, invitation_session, item_type_order, item_types, journal, member_requests, members,
    missing_shared_fields, other_sessions, profile, setup, shared_fields, sign_in, sign_in_code, sign_out,
    space_invitations, space_language, space_settings, spaces,
};
use crate::http::middleware::{enter_space, in_current_language, only_managers, only_members, only_superadmins};
use crate::models::{Space, User};
use crate::support::addresses::{
    self, ADMIN_INSTALLATION, ADMIN_NEW_SPACE, ADMIN_SPACE, ADMIN_SPACE_CLOSURE, ADMIN_SPACE_DELETION,
    ADMIN_SPACE_MANAGER, ADMIN_SPACE_REQUEST, ADMIN_SPACE_VISIT, ADMIN_SPACES, AGREEMENT, Address, CONFIRM_EMAIL,
    FIELD, FIELD_ORDER, FIELD_SHARING, FIELDS, INVITATION, INVITATION_SESSION, ITEM_TYPE, ITEM_TYPE_ORDER, ITEM_TYPES,
    LEAVE_SPACE, MEMBER, MEMBER_REQUEST, MEMBERS, MISSING_SHARED_FIELDS, NEW_FIELD, NEW_ITEM_TYPE, NEW_SHARED_FIELD,
    OTHER_SESSIONS, PROFILE, PROFILE_EMAIL, SHARED_FIELD, SHARED_FIELDS, SIGN_IN, SIGN_IN_CODE, SIGN_OUT,
    SPACE_INVITATION, SPACE_INVITATIONS, SPACE_JOURNAL, SPACE_LANGUAGE, SPACE_SETTINGS, UNDO_EMAIL,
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

    route.get(INVITATION, invitation::show);
    route.post(INVITATION, invitation::store);
    route.post(INVITATION_SESSION, invitation_session::store);
    route.delete(INVITATION_SESSION, invitation_session::destroy);

    route
        .middleware((
            Authenticate,
            only_superadmins,
            in_current_language(addresses::MAIN_SITE),
        ))
        .group(administration);

    // `{tenant}` is the address of a space. Every page of a space goes in this group, which opens it...
    route.middleware(inside_space(addresses::SPACES)).group(|route| {
        route.get("/{tenant}", spaces::show);

        route.middleware(only_members).group(|route| {
            route.get(LEAVE_SPACE.en, departure::create);
            route.get(
                LEAVE_SPACE.fr,
                async |user: Authenticated<User>, space: Current<Space>| departure::create(user, space).await,
            );
            route.post(LEAVE_SPACE.en, departure::store);
            route.post(
                LEAVE_SPACE.fr,
                async |user: Authenticated<User>, space: Current<Space>| departure::store(user, space).await,
            );
        });

        // Not for managers only: once they agreed to another role, the page still says that the request is over...
        route.get(AGREEMENT.en, agreements::show);
        route.get(
            AGREEMENT.fr,
            async |user: Authenticated<User>, space: Current<Space>, params: Params<AgreementParams>| {
                agreements::show(user, space, params).await
            },
        );
        route.post(AGREEMENT.en, agreements::store);
        route.post(
            AGREEMENT.fr,
            async |user: Authenticated<User>, space: Current<Space>, params: Params<AgreementParams>| {
                agreements::store(user, space, params).await
            },
        );
        route.delete(AGREEMENT.en, agreements::destroy);
        route.delete(
            AGREEMENT.fr,
            async |user: Authenticated<User>, space: Current<Space>, params: Params<AgreementParams>| {
                agreements::destroy(user, space, params).await
            },
        );

        route.middleware(only_managers).group(management);
    });

    route.fallback(async || laravel::abort(404));
}

/// The pages of a space for its managers.
fn management(route: &mut Router) {
    route.middleware(only_members).group(|route| {
        route.get(SPACE_LANGUAGE.en, space_language::edit);
        route.get(SPACE_LANGUAGE.fr, async |space: Current<Space>| {
            space_language::edit(space).await
        });
        route.put(SPACE_LANGUAGE.en, space_language::update);
        route.put(
            SPACE_LANGUAGE.fr,
            async |user: Authenticated<User>, space: Current<Space>, form: Valid<LanguageForm>| {
                space_language::update(user, space, form).await
            },
        );
    });

    route.get(SPACE_SETTINGS.en, space_settings::edit);
    route.get(SPACE_SETTINGS.fr, async |space: Current<Space>| {
        space_settings::edit(space).await
    });
    route.put(SPACE_SETTINGS.en, space_settings::update);
    route.put(
        SPACE_SETTINGS.fr,
        async |user: Authenticated<User>, space: Current<Space>, form: Valid<SettingsForm>| {
            space_settings::update(user, space, form).await
        },
    );

    route.get(SPACE_JOURNAL.en, journal::index);

    route.get(ITEM_TYPES.en, item_types::index);
    route.get(ITEM_TYPES.fr, async |space: Current<Space>| {
        item_types::index(space).await
    });
    route.post(ITEM_TYPES.en, item_types::store);
    route.post(
        ITEM_TYPES.fr,
        async |user: Authenticated<User>, space: Current<Space>, form: Valid<ItemTypeForm>| {
            item_types::store(user, space, form).await
        },
    );
    route.get(NEW_ITEM_TYPE.en, item_types::create);
    route.get(NEW_ITEM_TYPE.fr, async |space: Current<Space>| {
        item_types::create(space).await
    });
    route.put(ITEM_TYPE_ORDER.en, item_type_order::update);
    route.put(
        ITEM_TYPE_ORDER.fr,
        async |space: Current<Space>, form: Valid<NewOrder>| item_type_order::update(space, form).await,
    );
    route.get(ITEM_TYPE.en, item_types::edit);
    route.get(
        ITEM_TYPE.fr,
        async |space: Current<Space>, params: Params<ItemTypeParams>| item_types::edit(space, params).await,
    );
    route.put(ITEM_TYPE.en, item_types::update);
    route.put(
        ITEM_TYPE.fr,
        async |user: Authenticated<User>,
               space: Current<Space>,
               params: Params<ItemTypeParams>,
               form: Valid<ItemTypeForm>| { item_types::update(user, space, params, form).await },
    );
    route.delete(ITEM_TYPE.en, item_types::destroy);
    route.delete(
        ITEM_TYPE.fr,
        async |user: Authenticated<User>, space: Current<Space>, params: Params<ItemTypeParams>| {
            item_types::destroy(user, space, params).await
        },
    );

    route.get(FIELDS.en, fields::index);
    route.get(
        FIELDS.fr,
        async |space: Current<Space>, params: Params<ItemTypeParams>| fields::index(space, params).await,
    );
    route.post(FIELDS.en, fields::store);
    route.post(
        FIELDS.fr,
        async |user: Authenticated<User>,
               space: Current<Space>,
               params: Params<ItemTypeParams>,
               form: Valid<FieldForm>| { fields::store(user, space, params, form).await },
    );
    route.get(NEW_FIELD.en, fields::create);
    route.get(
        NEW_FIELD.fr,
        async |space: Current<Space>, params: Params<ItemTypeParams>| fields::create(space, params).await,
    );
    route.put(FIELD_ORDER.en, field_order::update);
    route.put(
        FIELD_ORDER.fr,
        async |space: Current<Space>, params: Params<ItemTypeParams>, form: Valid<NewFieldOrder>| {
            field_order::update(space, params, form).await
        },
    );
    route.get(FIELD.en, fields::edit);
    route.get(FIELD.fr, async |space: Current<Space>, params: Params<FieldParams>| {
        fields::edit(space, params).await
    });
    route.put(FIELD.en, fields::update);
    route.put(
        FIELD.fr,
        async |user: Authenticated<User>,
               space: Current<Space>,
               params: Params<FieldParams>,
               form: Valid<FieldForm>| { fields::update(user, space, params, form).await },
    );
    route.delete(FIELD.en, fields::destroy);
    route.delete(
        FIELD.fr,
        async |user: Authenticated<User>, space: Current<Space>, params: Params<FieldParams>| {
            fields::destroy(user, space, params).await
        },
    );
    route.post(FIELD_SHARING.en, field_sharing::store);
    route.post(
        FIELD_SHARING.fr,
        async |user: Authenticated<User>, space: Current<Space>, params: Params<FieldParams>| {
            field_sharing::store(user, space, params).await
        },
    );
    route.get(MISSING_SHARED_FIELDS.en, missing_shared_fields::index);
    route.get(
        MISSING_SHARED_FIELDS.fr,
        async |space: Current<Space>, params: Params<ItemTypeParams>| missing_shared_fields::index(space, params).await,
    );
    route.post(MISSING_SHARED_FIELDS.en, missing_shared_fields::store);
    route.post(
        MISSING_SHARED_FIELDS.fr,
        async |user: Authenticated<User>,
               space: Current<Space>,
               params: Params<ItemTypeParams>,
               form: Valid<SharedFieldChoice>| {
            missing_shared_fields::store(user, space, params, form).await
        },
    );

    route.get(SHARED_FIELDS.en, shared_fields::index);
    route.get(SHARED_FIELDS.fr, async |space: Current<Space>| {
        shared_fields::index(space).await
    });
    route.post(SHARED_FIELDS.en, shared_fields::store);
    route.post(
        SHARED_FIELDS.fr,
        async |user: Authenticated<User>, space: Current<Space>, form: Valid<FieldForm>| {
            shared_fields::store(user, space, form).await
        },
    );
    route.get(NEW_SHARED_FIELD.en, shared_fields::create);
    route.get(NEW_SHARED_FIELD.fr, async |space: Current<Space>| {
        shared_fields::create(space).await
    });
    route.get(SHARED_FIELD.en, shared_fields::edit);
    route.get(
        SHARED_FIELD.fr,
        async |space: Current<Space>, params: Params<SharedFieldParams>| shared_fields::edit(space, params).await,
    );
    route.put(SHARED_FIELD.en, shared_fields::update);
    route.put(
        SHARED_FIELD.fr,
        async |user: Authenticated<User>,
               space: Current<Space>,
               params: Params<SharedFieldParams>,
               form: Valid<FieldForm>| { shared_fields::update(user, space, params, form).await },
    );
    route.delete(SHARED_FIELD.en, shared_fields::destroy);
    route.delete(
        SHARED_FIELD.fr,
        async |user: Authenticated<User>,
               space: Current<Space>,
               params: Params<SharedFieldParams>,
               named: Valid<NamedTypes>| { shared_fields::destroy(user, space, params, named).await },
    );

    route.get(MEMBERS.en, members::index);
    route.get(MEMBERS.fr, async |user: Authenticated<User>, space: Current<Space>| {
        members::index(user, space).await
    });
    route.put(MEMBER.en, members::update);
    route.put(
        MEMBER.fr,
        async |user: Authenticated<User>, space: Current<Space>, params: Params<MemberParams>, form: Valid<NewRole>| {
            members::update(user, space, params, form).await
        },
    );
    route.delete(MEMBER.en, members::destroy);
    route.delete(
        MEMBER.fr,
        async |user: Authenticated<User>, space: Current<Space>, params: Params<MemberParams>| {
            members::destroy(user, space, params).await
        },
    );

    route.post(MEMBER_REQUEST.en, member_requests::store);
    route.post(
        MEMBER_REQUEST.fr,
        async |user: Authenticated<User>,
               space: Current<Space>,
               params: Params<MemberParams>,
               form: Valid<NewRequest>| { member_requests::store(user, space, params, form).await },
    );
    route.delete(MEMBER_REQUEST.en, member_requests::destroy);
    route.delete(
        MEMBER_REQUEST.fr,
        async |user: Authenticated<User>, space: Current<Space>, params: Params<MemberParams>| {
            member_requests::destroy(user, space, params).await
        },
    );

    route.post(SPACE_INVITATIONS.en, space_invitations::store);
    route.post(
        SPACE_INVITATIONS.fr,
        async |user: Authenticated<User>, space: Current<Space>, form: Valid<NewInvitation>| {
            space_invitations::store(user, space, form).await
        },
    );
    route.put(SPACE_INVITATION.en, space_invitations::update);
    route.put(
        SPACE_INVITATION.fr,
        async |user: Authenticated<User>, space: Current<Space>, params: Params<InvitationParams>| {
            space_invitations::update(user, space, params).await
        },
    );
    route.delete(SPACE_INVITATION.en, space_invitations::destroy);
    route.delete(
        SPACE_INVITATION.fr,
        async |user: Authenticated<User>, space: Current<Space>, params: Params<InvitationParams>| {
            space_invitations::destroy(user, space, params).await
        },
    );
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

    route.post(ADMIN_SPACE_VISIT.en, admin::visit::store);
    route.post(ADMIN_SPACE_VISIT.fr, async |user: Authenticated<User>, space: Space| {
        admin::visit::store(user, space).await
    });
    route.delete(ADMIN_SPACE_VISIT.en, admin::visit::destroy);
    route.delete(ADMIN_SPACE_VISIT.fr, async |user: Authenticated<User>, space: Space| {
        admin::visit::destroy(user, space).await
    });

    route.post(ADMIN_SPACE_MANAGER.en, admin::first_manager::store);
    route.post(
        ADMIN_SPACE_MANAGER.fr,
        async |user: Authenticated<User>, space: Space, form: Valid<FirstManager>| {
            admin::first_manager::store(user, space, form).await
        },
    );
    route.put(ADMIN_SPACE_MANAGER.en, admin::first_manager::update);
    route.put(
        ADMIN_SPACE_MANAGER.fr,
        async |user: Authenticated<User>, space: Space| admin::first_manager::update(user, space).await,
    );
    route.delete(ADMIN_SPACE_MANAGER.en, admin::first_manager::destroy);
    route.delete(
        ADMIN_SPACE_MANAGER.fr,
        async |user: Authenticated<User>, space: Space| admin::first_manager::destroy(user, space).await,
    );

    route.post(ADMIN_SPACE_REQUEST.en, admin::manager_requests::store);
    route.post(
        ADMIN_SPACE_REQUEST.fr,
        async |user: Authenticated<User>, space: Space, params: Params<RequestParams>| {
            admin::manager_requests::store(user, space, params).await
        },
    );
    route.delete(ADMIN_SPACE_REQUEST.en, admin::manager_requests::destroy);
    route.delete(
        ADMIN_SPACE_REQUEST.fr,
        async |user: Authenticated<User>, space: Space, params: Params<RequestParams>| {
            admin::manager_requests::destroy(user, space, params).await
        },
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

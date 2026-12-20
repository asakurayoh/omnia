//! The help answers signed in or not: a visitor reads the public pages, and `sign_in_for_restricted_help` sends them to
//! sign in for the others.

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::help::{self, Reader};
use crate::models::{Setting, User};

/// The help pages the reader may read, by section.
pub async fn index(auth: Auth<User>) -> laravel::Result<Page> {
    let reader = reader(&auth).await?;
    let locale = Setting::current().await?.locale;

    Ok(inertia::render(
        "Help/Index",
        props! { sections => help::sections_readable_by(&reader, locale) },
    ))
}

/// A page the reader may not read answers 404, like one that doesn't exist.
pub async fn show(auth: Auth<User>, Params(slug): Params<String>) -> laravel::Result<Page> {
    let Some(page) = help::Page::find(&slug) else {
        laravel::abort!(404);
    };
    if !page.readable_by(&reader(&auth).await?) {
        laravel::abort!(404);
    }
    let content = page.content(Setting::current().await?.locale);

    Ok(inertia::render(
        "Help/Show",
        props! {
            section => page.section,
            title => content.title,
            html => content.html,
        },
    ))
}

async fn reader(auth: &Auth<User>) -> laravel::Result<Reader> {
    Ok(match auth.user().await? {
        Some(user) => Reader::User(user.permission_names().await?),
        None => Reader::Visitor,
    })
}

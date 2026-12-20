use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::help;
use crate::models::{Setting, User};

/// The help pages the user may read, by section.
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let permissions = user.permission_names().await?;
    let locale = Setting::current().await?.locale;

    Ok(inertia::render(
        "Help/Index",
        props! { sections => help::sections_readable_with(&permissions, locale) },
    ))
}

/// A page the user may not read answers 404, like one that doesn't exist.
pub async fn show(Authenticated(user): Authenticated<User>, Params(slug): Params<String>) -> laravel::Result<Page> {
    let Some(page) = help::Page::find(&slug) else {
        laravel::abort!(404);
    };
    if !page.readable_with(&user.permission_names().await?) {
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

use laravel::head::{self, Head};
use laravel::inertia::{self, Page};
use laravel::lang;

#[laravel::auth::page(home)]
pub async fn show() -> Page {
    head::merge(Head::new().title(lang::get!("Home page")));

    inertia::render("Home", ())
}

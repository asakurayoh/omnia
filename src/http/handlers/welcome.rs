use laravel::head::{self, Head};
use laravel::inertia::{self, Page};
use laravel::lang;

pub async fn show() -> Page {
    let tagline = lang::get!("Manage your collection of everything");
    head::merge(Head::new().exact_title(format!("Omnia – {tagline}")));

    inertia::render("Welcome", ())
}

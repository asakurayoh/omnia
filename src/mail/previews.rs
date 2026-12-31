use std::any::type_name;

use laravel::mail::{self, Email, Mailable};
use laravel::prelude::*;

/// An email built with made-up data, to see it without sending it.
pub struct Preview {
    mailable: &'static str,
    render: Box<dyn Fn() -> laravel::Result<Email>>,
}

impl Preview {
    /// `build` calls the email's real constructor.
    pub fn new<M: Mailable>(build: fn() -> laravel::Result<M>) -> Self {
        Self {
            mailable: type_name::<M>().rsplit("::").next().unwrap_or_default(),
            render: Box::new(move || mail::render(build()?)),
        }
    }

    pub fn key(&self) -> String {
        self.mailable.kebab()
    }

    pub fn name(&self) -> String {
        self.mailable.headline()
    }

    /// Render the email in the current language.
    pub fn render(&self) -> laravel::Result<Email> {
        (self.render)()
    }
}

use laravel::mail::{Address, Mailable, Message};

use crate::models::Installation;

/// An email whose sender has the name of the main site.
pub struct FromSite<M> {
    pub email: M,
    name: String,
}

impl<M> FromSite<M> {
    pub fn new(email: M, installation: &Installation) -> Self {
        Self {
            email,
            name: installation.name.clone(),
        }
    }
}

impl<M: Mailable> Mailable for FromSite<M> {
    fn build(&self) -> laravel::Result<Message> {
        let sender = Address::new(laravel::config().mail.from.email()).with_name(&self.name);

        Ok(self.email.build()?.from(sender))
    }
}

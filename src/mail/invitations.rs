//! The emails that invite someone to a space.

use laravel::lang;
use laravel::mail::Mailable;

use crate::models::Role;

#[derive(Mailable)]
#[mail(subject = Self::subject)]
pub struct SpaceInvitation {
    pub space: String,
    pub space_url: String,
    pub inviter: String,
    pub role: Role,
    pub url: String,
}

impl SpaceInvitation {
    pub fn new(
        space: impl Into<String>,
        space_url: impl Into<String>,
        inviter: impl Into<String>,
        role: Role,
        url: impl Into<String>,
    ) -> Self {
        Self {
            space: space.into(),
            space_url: space_url.into(),
            inviter: inviter.into(),
            role,
            url: url.into(),
        }
    }

    fn subject(&self) -> String {
        lang::get!("Join “:space” on Omnia", space = self.space)
    }
}

/// To the first manager of a space, with what to do first.
#[derive(Mailable)]
#[mail(subject = Self::subject)]
pub struct FirstManagerInvitation {
    pub space: String,
    pub space_url: String,
    pub inviter: String,
    pub url: String,
}

impl FirstManagerInvitation {
    pub fn new(
        space: impl Into<String>,
        space_url: impl Into<String>,
        inviter: impl Into<String>,
        url: impl Into<String>,
    ) -> Self {
        Self {
            space: space.into(),
            space_url: space_url.into(),
            inviter: inviter.into(),
            url: url.into(),
        }
    }

    fn subject(&self) -> String {
        lang::get!("Take charge of “:space” on Omnia", space = self.space)
    }
}

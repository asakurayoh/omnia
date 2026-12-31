//! The emails to the managers of a space that is deleted, then maybe restored.

use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "A space is being deleted")]
pub struct SpaceDeleted {
    pub space: String,
    /// The day its data will be erased, in the language of the email.
    pub date: String,
}

impl SpaceDeleted {
    pub fn new(space: impl Into<String>, date: impl Into<String>) -> Self {
        Self {
            space: space.into(),
            date: date.into(),
        }
    }
}

#[derive(Mailable)]
#[mail(subject = "A space was restored")]
pub struct SpaceRestored {
    pub space: String,
    pub url: String,
    pub is_closed: bool,
}

impl SpaceRestored {
    pub fn new(space: impl Into<String>, url: impl Into<String>, is_closed: bool) -> Self {
        Self {
            space: space.into(),
            url: url.into(),
            is_closed,
        }
    }
}

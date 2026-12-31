//! The emails about a change of address.

use laravel::mail::Mailable;

/// To the new address: the link that makes the change.
#[derive(Mailable)]
#[mail(subject = "Confirm your new address")]
pub struct ConfirmNewAddress {
    pub url: String,
}

impl ConfirmNewAddress {
    pub fn new(url: impl Into<String>) -> Self {
        Self { url: url.into() }
    }
}

/// To the new address, instead of the link, when it belongs to an account.
#[derive(Mailable)]
#[mail(subject = "This address already has an account")]
pub struct EmailAddressTaken {
    pub email: String,
}

impl EmailAddressTaken {
    pub fn new(email: impl Into<String>) -> Self {
        Self { email: email.into() }
    }
}

/// To the current address, when the change is asked for.
#[derive(Mailable)]
#[mail(subject = "A change of address was requested")]
pub struct EmailChangeRequested {
    pub new_email: String,
    pub profile_url: String,
}

impl EmailChangeRequested {
    pub fn new(new_email: impl Into<String>, profile_url: impl Into<String>) -> Self {
        Self {
            new_email: new_email.into(),
            profile_url: profile_url.into(),
        }
    }
}

/// To the old address, once the change is made, with the link that undoes it.
#[derive(Mailable)]
#[mail(subject = "Your address was changed")]
pub struct EmailAddressChanged {
    pub new_email: String,
    pub undo_url: String,
}

impl EmailAddressChanged {
    pub fn new(new_email: impl Into<String>, undo_url: impl Into<String>) -> Self {
        Self {
            new_email: new_email.into(),
            undo_url: undo_url.into(),
        }
    }
}

/// To the address that an undone change replaces. It has no link: the address may be a thief's.
#[derive(Mailable)]
#[mail(subject = "A change of address was undone")]
pub struct EmailChangeUndone;

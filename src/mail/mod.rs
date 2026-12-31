mod email_changes;
mod from_site;
mod previews;
mod sign_in_code;
mod test_email;

pub use email_changes::{
    ConfirmNewAddress, EmailAddressChanged, EmailAddressTaken, EmailChangeRequested, EmailChangeUndone,
};
pub use from_site::FromSite;
pub use previews::Preview;
pub use sign_in_code::SignInCode;
pub use test_email::TestEmail;

/// Every email of the application, for `/_dev/mail`. A test fails when one is missing.
pub fn previews() -> Vec<Preview> {
    vec![
        Preview::new(|| Ok(TestEmail::new("ann@example.com"))),
        Preview::new(|| Ok(SignInCode::new("K7MXR4"))),
        Preview::new(|| {
            Ok(ConfirmNewAddress::new(
                "https://example.com/profile/email/confirm?token=K7MXR4",
            ))
        }),
        Preview::new(|| Ok(EmailAddressTaken::new("ann@example.com"))),
        Preview::new(|| {
            Ok(EmailChangeRequested::new(
                "ann.roy@example.com",
                "https://example.com/profile",
            ))
        }),
        Preview::new(|| {
            Ok(EmailAddressChanged::new(
                "ann.roy@example.com",
                "https://example.com/profile/email/undo?token=K7MXR4",
            ))
        }),
        Preview::new(|| Ok(EmailChangeUndone)),
    ]
}

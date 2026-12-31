mod from_site;
mod previews;
mod sign_in_code;
mod test_email;

pub use from_site::FromSite;
pub use previews::Preview;
pub use sign_in_code::SignInCode;
pub use test_email::TestEmail;

/// Every email of the application, for `/_dev/mail`. A test fails when one is missing.
pub fn previews() -> Vec<Preview> {
    vec![
        Preview::new(|| Ok(TestEmail::new("ann@example.com"))),
        Preview::new(|| Ok(SignInCode::new("K7MXR4"))),
    ]
}

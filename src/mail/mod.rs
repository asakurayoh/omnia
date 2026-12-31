mod previews;
mod test_email;

pub use previews::Preview;
pub use test_email::TestEmail;

/// Every email of the application, for `/_dev/mail`. A test fails when one is missing.
pub fn previews() -> Vec<Preview> {
    vec![Preview::new(|| Ok(TestEmail::new("ann@example.com")))]
}

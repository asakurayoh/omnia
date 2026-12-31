use laravel::mail::Mailable;

/// Proves that emails reach their destination, without going through a feature that sends one.
#[derive(Mailable)]
#[mail(subject = "Omnia can send emails")]
pub struct TestEmail {
    pub recipient: String,
}

impl TestEmail {
    pub fn new(recipient: impl Into<String>) -> Self {
        Self {
            recipient: recipient.into(),
        }
    }
}

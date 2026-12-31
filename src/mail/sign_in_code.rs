use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "Your Omnia sign-in code")]
pub struct SignInCode {
    pub code: String,
}

impl SignInCode {
    pub fn new(code: impl Into<String>) -> Self {
        Self { code: code.into() }
    }
}

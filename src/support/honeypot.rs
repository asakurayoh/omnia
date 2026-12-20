use spatie_honeypot::{Fields, Honeypot};

/// Fresh honeypot fields for a form posting to a route behind `protect_against_spam`.
pub async fn fields() -> laravel::Result<Fields> {
    Ok(laravel::resolve::<Honeypot>().await?.fields()?)
}

use laravel::queue::{Queueable, job};
use laravel::str::Ulid;
use laravel::{hash, mail};
use tenancy::queue::TenantAware;

use crate::actions::sign_in::new_code;
use crate::mail::SignInCode;
use crate::models::{Installation, SignInRequest, User};
use crate::support::locale::Locale;

/// Create the code of a request, then send it if the address has an account.
///
/// The code is created here, so that it is never in the queue. A new try creates another one.
#[derive(Queueable)]
pub struct SendSignInCode {
    pub request_id: Ulid,
}

#[job(tries = 3, backoff = [5.seconds(), 20.seconds()])]
impl SendSignInCode {
    fn middleware(&self) -> TenantAware {
        TenantAware
    }

    async fn handle(self) -> laravel::Result<()> {
        let Some(request) = SignInRequest::find(self.request_id)
            .await?
            .filter(SignInRequest::is_open)
        else {
            return Ok(());
        };

        let code = new_code();
        let hash = hash::make(&code).await?;
        let stored = SignInRequest::query()
            .filter(SignInRequest::id.eq(request.id))
            .filter(SignInRequest::closed_at.is_null() & SignInRequest::rescued.eq(false))
            .update()
            .code_hash(hash)
            .await?;
        if stored == 0 {
            return Ok(());
        }

        if let Some(user) = User::query().filter(User::email.eq(&request.email)).first().await? {
            let language = Installation::current().await?.language.unwrap_or(Locale::En);
            mail::to(&user)
                .locale(language.code())
                .send(SignInCode::new(code))
                .await?;
        }

        Ok(())
    }
}

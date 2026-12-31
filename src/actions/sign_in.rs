//! Signing in with a code sent by email.

use std::iter;
use std::time::Duration;

use laravel::model::{create, update};
use laravel::str::{self, Ulid};
use laravel::time::{Timestamp, ToSpan};
use laravel::{db, hash};

use crate::actions::superadmins;
use crate::jobs::SendSignInCode;
use crate::models::{SignInRequest, User};

/// Too many codes were asked for: try again after `wait`.
#[derive(Debug)]
pub struct TooSoon {
    pub wait: Duration,
}

/// How many requests are allowed within a duration, in seconds.
type Limit = (usize, u64);

/// Without the characters that look alike, nor the vowels, which could spell a word.
const CODE_CHARACTERS: &str = "BCDFGHJKMNPQRSTVWXZ23456789";
/// How long a code works.
const VALIDITY: Duration = Duration::from_secs(10 * 60);
const MAX_TRIES: i16 = 5;
const PER_ADDRESS: [Limit; 2] = [(1, 60), (5, 3600)];
const PER_NETWORK: [Limit; 1] = [(20, 3600)];

/// Record that someone asks for a code. A job then sends it, if the address has an account: nothing here may depend on
/// that, or the answer would reveal it.
///
/// Laravel's own limiter gives tries back little by little, which allows more than the limit within an hour.
pub async fn request(email: &str, network: &str, remember: bool) -> laravel::Result<Result<SignInRequest, TooSoon>> {
    let recorded = db::connection("postgres")?
        .transaction(async |tx| {
            // One request at a time for the network, then for the address, so that the counts are right...
            for key in [format!("network:{network}"), format!("address:{email}")] {
                db::query!(tx, "SELECT pg_advisory_xact_lock(hashtextextended({key}, 0))")
                    .statement()
                    .await?;
            }

            let now = laravel::now().timestamp();
            SignInRequest::query()
                .filter(SignInRequest::created_at.lt(now - 24.hours()))
                .delete()
                .await?;

            let of_address = SignInRequest::query()
                .filter(SignInRequest::email.eq(email))
                .latest(SignInRequest::created_at)
                .limit(5)
                .pluck(SignInRequest::created_at)
                .await?;
            let of_network = SignInRequest::query()
                .filter(SignInRequest::network.eq(network))
                .latest(SignInRequest::created_at)
                .limit(20)
                .pluck(SignInRequest::created_at)
                .await?;
            let wait = wait(&of_address, &PER_ADDRESS).max(wait(&of_network, &PER_NETWORK));
            if !wait.is_zero() {
                return Ok(Err(TooSoon { wait }));
            }

            SignInRequest::query()
                .filter(SignInRequest::email.eq(email) & SignInRequest::closed_at.is_null())
                .update()
                .closed_at(now)
                .await?;

            create!(SignInRequest {
                email: email,
                network: network,
                remember: remember,
                expires_at: now + VALIDITY
            })
            .await
            .map(Ok)
        })
        .await?;

    if let Ok(request) = &recorded {
        SendSignInCode { request_id: request.id }.dispatch().await?;
    }

    Ok(recorded)
}

/// How long to wait before one more request, given the times of the previous ones, the latest first.
fn wait(times: &[Timestamp], limits: &[Limit]) -> Duration {
    let now = laravel::now().timestamp();

    limits
        .iter()
        .filter_map(|(count, seconds)| {
            let age = Duration::try_from(now.duration_since(*times.get(count - 1)?)).unwrap_or_default();
            Duration::from_secs(*seconds).checked_sub(age)
        })
        .max()
        .unwrap_or_default()
}

/// Use a code, and return the account it signs in to with whether to stay signed in.
///
/// Every refusal looks the same, so nothing tells why, or whether the account exists.
pub async fn verify(request_id: Ulid, code: &str) -> laravel::Result<Option<(User, bool)>> {
    db::connection("postgres")?
        .transaction(async |_| {
            let found = SignInRequest::query().lock_for_update().find(request_id).await?;
            let Some(mut request) = found else {
                return Ok(None);
            };

            if !request.is_open() || request.tries >= MAX_TRIES {
                return Ok(None);
            }

            let matches = match &request.code_hash {
                Some(expected) => hash::check(code, expected).await,
                // As slow as a check, so that the time doesn't tell when the job creates the code...
                None => hash::make("no code yet").await.map(|_| false)?,
            };
            if !matches {
                // Committed, since this isn't an error...
                update!(request { tries += 1 }).await?;
                return Ok(None);
            }

            update!(request {
                closed_at: laravel::now()
            })
            .await?;
            let user = User::find_by_email(&request.email).await?;

            Ok(user.map(|user| (user, request.remember)))
        })
        .await
}

/// Replace the code that a superadmin asked for in their browser, and return the new one, for when emails no longer
/// leave the server.
pub async fn rescue(email: &str) -> laravel::Result<String> {
    let user = superadmins::account(email).await?;
    if !user.superadmin {
        return Err(laravel::Error::msg(format!("{} isn't a superadmin", user.email)));
    }

    let code = new_code();
    let hash = hash::make(&code).await?;
    let now = laravel::now().timestamp();
    // An address has a single open request. `rescued` keeps an email that is still in the queue from replacing the code.
    let replaced = SignInRequest::query()
        .filter(SignInRequest::email.eq(&user.email) & SignInRequest::closed_at.is_null())
        .filter(SignInRequest::expires_at.gt(now))
        .update()
        .code_hash(hash)
        .rescued(true)
        .tries(0)
        .expires_at(now + VALIDITY)
        .await?;
    if replaced == 0 {
        return Err(laravel::Error::msg(
            "No code is pending. Ask for a code in the browser first, then run this command again",
        ));
    }

    Ok(code)
}

/// Six letters and digits, each as likely as the others: `str::random` draws from the system's secure generator.
pub fn new_code() -> String {
    iter::repeat_with(|| str::random(64))
        .flat_map(String::into_bytes)
        .map(char::from)
        .filter(|character| CODE_CHARACTERS.contains(*character))
        .take(6)
        .collect()
}

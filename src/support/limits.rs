//! Limits counted in the database.
//!
//! Laravel's own limiter gives tries back little by little, which allows more than the limit within an hour.

use std::time::Duration;

use laravel::lang;
use laravel::time::Timestamp;

/// How many requests are allowed within a duration, in seconds.
pub type Limit = (usize, u64);

/// Too many requests were made: try again after `wait`.
#[derive(Debug)]
pub struct TooSoon {
    pub wait: Duration,
}

impl TooSoon {
    /// What to tell the person.
    pub fn explain(&self) -> String {
        let minutes = self.wait.as_secs().div_ceil(60).max(1);

        lang::choice!(
            minutes,
            "Too many requests. Try again in :count minute.",
            "Too many requests. Try again in :count minutes.",
        )
    }
}

/// How long to wait before one more request, given the times of the previous ones, the latest first.
pub fn wait(times: &[Timestamp], limits: &[Limit]) -> Duration {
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

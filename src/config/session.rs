use laravel::config::Config;
use laravel::time::ToSpan;

/// Set here rather than in the environment: people are told how long they stay signed in.
pub fn limit_sessions(config: &mut Config) {
    config.session.expire_on_close = true;
    config.session.lifetime = 2.hours().into();
}

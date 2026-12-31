use laravel::config::Config;
use laravel::config::logging::{LogChannel, LogFormat};

/// In the `local` environment, also keep the logs in files, which the developer toolbar reads.
pub fn keep_local_logs(config: &mut Config) {
    if config.app.env.is_local() {
        config
            .logging
            .channels
            .push(LogChannel::daily().format(LogFormat::Json));
        config.logging.days = 2;
    }
}

use laravel::config::app::Environment;
use laravel::config::logging::{Destination, LogChannel, LogFormat, Logging};
use laravel::config::{self, Env};

/// Locally, the logs also go to daily files, as JSON, that the dev toolbar's page of logs reads (see
/// `docs/dev-toolbar.md#logs`). Everywhere else, `LOG_CHANNEL` alone decides.
#[config::section]
fn logging(env: &Env) -> Logging {
    let mut logging = Logging::from_env(env);

    if env
        .get::<Environment>("APP_ENV")
        .is_some_and(|environment| environment.is_local())
    {
        write_daily_json(&mut logging.channels);
    }

    logging
}

/// A `daily` channel that `LOG_CHANNEL` already lists keeps its level.
fn write_daily_json(channels: &mut Vec<LogChannel>) {
    match channels
        .iter_mut()
        .find(|channel| channel.destination == Destination::Daily)
    {
        Some(daily) => daily.format = Some(LogFormat::Json),
        None => channels.push(LogChannel::daily().format(LogFormat::Json)),
    }
}

#[cfg(test)]
mod tests {
    use laravel::config::Env;
    use laravel::config::logging::LogChannel;

    use super::{LogFormat, logging};

    fn channels(vars: &[(&str, &str)]) -> Vec<LogChannel> {
        logging(&Env::from_iter(vars.iter().copied())).channels
    }

    #[test]
    fn local_logs_also_go_to_daily_files() {
        assert_eq!(
            channels(&[("APP_ENV", "local"), ("LOG_CHANNEL", "stderr")]),
            [LogChannel::stderr(), LogChannel::daily().format(LogFormat::Json)]
        );
    }

    #[test]
    fn a_daily_channel_is_not_doubled_and_keeps_its_level() {
        let vars = [
            ("APP_ENV", "local"),
            ("LOG_CHANNEL", "daily"),
            ("LOG_DAILY_LEVEL", "warn"),
        ];

        assert_eq!(
            channels(&vars),
            [LogChannel::daily().level("warn").format(LogFormat::Json)]
        );
    }

    #[test]
    fn a_server_writes_only_where_it_is_told() {
        assert_eq!(
            channels(&[("APP_ENV", "production"), ("LOG_CHANNEL", "stderr")]),
            [LogChannel::stderr()]
        );
        assert_eq!(channels(&[]), [LogChannel::stderr()]);
    }
}

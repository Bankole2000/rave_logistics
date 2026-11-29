//! Configuration from environment variables. Every variable is documented in `.env.example`.

use std::{net::SocketAddr, str::FromStr, time::Duration};

use anyhow::{Context, bail};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogFormat {
    Pretty,
    Json,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub redis_url: String,
    pub bind_addr: SocketAddr,
    /// How long the relay waits before looking for new outbox rows when it found none.
    pub outbox_poll: Duration,
    /// Most outbox rows the relay moves in one transaction.
    pub outbox_batch_size: i64,
    /// Whether worker serves the jobs dashboard. It has no sign-in, so a deployed environment
    /// keeps it off or reachable only from a private network.
    pub dashboard: bool,
    pub log_format: LogFormat,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    /// Reads the configuration through `lookup`, so tests don't touch the process environment.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> anyhow::Result<Self> {
        let or = |key: &str, default: &str| lookup(key).unwrap_or_else(|| default.to_owned());
        let database_url = lookup("DATABASE_URL").context(
            "DATABASE_URL is not set: copy apps/worker/.env.example to apps/worker/.env",
        )?;
        let poll_ms: u64 = parse(&or("OUTBOX_POLL_MS", "500"), "OUTBOX_POLL_MS")?;
        let outbox_batch_size: i64 = parse(&or("OUTBOX_BATCH_SIZE", "100"), "OUTBOX_BATCH_SIZE")?;
        if outbox_batch_size < 1 {
            bail!("OUTBOX_BATCH_SIZE must be at least 1");
        }
        let dashboard_default = if cfg!(debug_assertions) {
            "true"
        } else {
            "false"
        };
        Ok(Self {
            database_url,
            redis_url: or("REDIS_URL", "redis://127.0.0.1:16382"),
            bind_addr: parse(
                &or("WORKER_BIND_ADDR", "127.0.0.1:18083"),
                "WORKER_BIND_ADDR",
            )?,
            outbox_poll: Duration::from_millis(poll_ms),
            outbox_batch_size,
            dashboard: parse(
                &or("WORKER_DASHBOARD", dashboard_default),
                "WORKER_DASHBOARD",
            )?,
            log_format: match or("WORKER_LOG_FORMAT", "pretty").as_str() {
                "pretty" => LogFormat::Pretty,
                "json" => LogFormat::Json,
                other => bail!("WORKER_LOG_FORMAT must be pretty or json, not {other:?}"),
            },
        })
    }
}

fn parse<T: FromStr>(value: &str, key: &str) -> anyhow::Result<T>
where
    T::Err: std::fmt::Display,
{
    value
        .trim()
        .parse()
        .map_err(|e| anyhow::anyhow!("{key}: {e} (got {value:?})"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lookup<'a>(vars: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |key| {
            vars.iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| (*v).to_owned())
        }
    }

    #[test]
    fn defaults_match_the_wave_contract() {
        let config = Config::from_lookup(lookup(&[("DATABASE_URL", "postgres://x")])).unwrap();
        assert_eq!(config.redis_url, "redis://127.0.0.1:16382");
        assert_eq!(config.bind_addr.to_string(), "127.0.0.1:18083");
        assert_eq!(config.outbox_poll, Duration::from_millis(500));
        assert_eq!(config.outbox_batch_size, 100);
        assert_eq!(config.log_format, LogFormat::Pretty);
    }

    #[test]
    fn missing_database_url_is_an_error() {
        let err = Config::from_lookup(lookup(&[])).unwrap_err();
        assert!(err.to_string().contains("DATABASE_URL"));
    }

    #[test]
    fn batch_size_must_be_positive() {
        let err = Config::from_lookup(lookup(&[
            ("DATABASE_URL", "postgres://x"),
            ("OUTBOX_BATCH_SIZE", "0"),
        ]))
        .unwrap_err();
        assert!(err.to_string().contains("OUTBOX_BATCH_SIZE"));
    }

    #[test]
    fn dashboard_can_be_turned_off() {
        let config = Config::from_lookup(lookup(&[
            ("DATABASE_URL", "postgres://x"),
            ("WORKER_DASHBOARD", "false"),
        ]))
        .unwrap();
        assert!(!config.dashboard);
    }
}

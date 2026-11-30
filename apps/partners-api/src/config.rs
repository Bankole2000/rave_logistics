//! Configuration from environment variables. Every variable is documented in `.env.example`.

use std::{net::SocketAddr, str::FromStr, time::Duration};

use anyhow::{Context, bail};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogFormat {
    Pretty,
    Json,
}

impl FromStr for LogFormat {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "pretty" => Ok(Self::Pretty),
            "json" => Ok(Self::Json),
            other => bail!("PARTNERS_API_LOG_FORMAT must be pretty or json, got {other:?}"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Config {
    pub bind_addr: SocketAddr,
    /// Base URL of api, without a trailing slash.
    pub api_url: String,
    /// How long the health check waits for api's `/health`.
    pub api_timeout: Duration,
    /// Allowed browser origins. Partners call from their servers and `/docs` is same-origin,
    /// so the default is none.
    pub cors_origins: Vec<String>,
    pub log_format: LogFormat,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    /// Builds the configuration from any key lookup, so tests don't touch the process environment.
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> anyhow::Result<Self> {
        let or = |key: &str, default: &str| get(key).unwrap_or_else(|| default.to_owned());

        let api_url = or("API_URL", "http://127.0.0.1:18082")
            .trim()
            .trim_end_matches('/')
            .to_owned();
        if !(api_url.starts_with("http://") || api_url.starts_with("https://")) {
            bail!("API_URL must start with http:// or https://, got {api_url:?}");
        }
        let timeout_ms: u64 = or("PARTNERS_API_API_TIMEOUT_MS", "2000")
            .trim()
            .parse()
            .context("PARTNERS_API_API_TIMEOUT_MS must be a whole number of milliseconds")?;
        if timeout_ms == 0 {
            bail!("PARTNERS_API_API_TIMEOUT_MS must be greater than 0");
        }

        Ok(Self {
            bind_addr: or("PARTNERS_API_BIND_ADDR", "127.0.0.1:18084")
                .parse()
                .context("PARTNERS_API_BIND_ADDR must be host:port")?,
            api_url,
            api_timeout: Duration::from_millis(timeout_ms),
            cors_origins: parse_list(&or("PARTNERS_API_CORS_ORIGINS", "")),
            log_format: or("PARTNERS_API_LOG_FORMAT", "pretty").parse()?,
        })
    }
}

fn parse_list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lookup<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |key| {
            pairs
                .iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| (*v).to_owned())
        }
    }

    #[test]
    fn defaults_apply_when_nothing_is_set() {
        let config = Config::from_lookup(lookup(&[])).unwrap();
        assert_eq!(config.bind_addr.to_string(), "127.0.0.1:18084");
        assert_eq!(config.api_url, "http://127.0.0.1:18082");
        assert_eq!(config.api_timeout, Duration::from_millis(2000));
        assert!(config.cors_origins.is_empty());
        assert_eq!(config.log_format, LogFormat::Pretty);
    }

    #[test]
    fn api_url_loses_its_trailing_slash() {
        let config =
            Config::from_lookup(lookup(&[("API_URL", "https://api.example.test/")])).unwrap();
        assert_eq!(config.api_url, "https://api.example.test");
    }

    #[test]
    fn api_url_without_a_scheme_is_rejected() {
        assert!(Config::from_lookup(lookup(&[("API_URL", "127.0.0.1:18082")])).is_err());
    }

    #[test]
    fn cors_origins_are_trimmed_and_blank_entries_dropped() {
        let config = Config::from_lookup(lookup(&[(
            "PARTNERS_API_CORS_ORIGINS",
            " http://a.test , ,http://b.test",
        )]))
        .unwrap();
        assert_eq!(config.cors_origins, ["http://a.test", "http://b.test"]);
    }

    #[test]
    fn zero_or_non_numeric_timeout_is_rejected() {
        for value in ["0", "-1", "soon"] {
            let result = Config::from_lookup(lookup(&[("PARTNERS_API_API_TIMEOUT_MS", value)]));
            assert!(result.is_err(), "{value} should be rejected");
        }
    }

    #[test]
    fn invalid_log_format_is_rejected() {
        assert!(Config::from_lookup(lookup(&[("PARTNERS_API_LOG_FORMAT", "xml")])).is_err());
    }
}

//! Configuration from environment variables. Every variable is documented in `.env.example`.

use std::{net::SocketAddr, time::Duration};

use anyhow::{Context, bail};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogFormat {
    Pretty,
    Json,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub bind_addr: SocketAddr,
    /// Base URL of api, without a trailing slash.
    pub api_url: String,
    /// How long a call to api may take.
    pub api_timeout: Duration,
    pub log_format: LogFormat,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    /// Reads the configuration through `lookup`, so tests don't touch the process environment.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> anyhow::Result<Self> {
        let or = |key: &str, default: &str| lookup(key).unwrap_or_else(|| default.to_owned());
        let api_url = or("API_URL", "http://127.0.0.1:18082")
            .trim()
            .trim_end_matches('/')
            .to_owned();
        if !(api_url.starts_with("http://") || api_url.starts_with("https://")) {
            bail!("API_URL must start with http:// or https://, got {api_url:?}");
        }
        let timeout_ms: u64 = or("MCP_SERVER_API_TIMEOUT_MS", "2000")
            .trim()
            .parse()
            .context("MCP_SERVER_API_TIMEOUT_MS must be a whole number of milliseconds")?;
        if timeout_ms == 0 {
            bail!("MCP_SERVER_API_TIMEOUT_MS must be greater than 0");
        }
        Ok(Self {
            bind_addr: or("MCP_SERVER_BIND_ADDR", "127.0.0.1:18085")
                .parse()
                .context("MCP_SERVER_BIND_ADDR must be host:port")?,
            api_url,
            api_timeout: Duration::from_millis(timeout_ms),
            log_format: match or("MCP_SERVER_LOG_FORMAT", "pretty").as_str() {
                "pretty" => LogFormat::Pretty,
                "json" => LogFormat::Json,
                other => bail!("MCP_SERVER_LOG_FORMAT must be pretty or json, not {other:?}"),
            },
        })
    }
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
        let config = Config::from_lookup(lookup(&[])).unwrap();
        assert_eq!(config.bind_addr.to_string(), "127.0.0.1:18085");
        assert_eq!(config.api_url, "http://127.0.0.1:18082");
        assert_eq!(config.api_timeout, Duration::from_millis(2000));
        assert_eq!(config.log_format, LogFormat::Pretty);
    }

    #[test]
    fn api_url_needs_a_scheme_and_loses_its_trailing_slash() {
        assert!(Config::from_lookup(lookup(&[("API_URL", "127.0.0.1:18082")])).is_err());
        let config = Config::from_lookup(lookup(&[("API_URL", "https://api.test/")])).unwrap();
        assert_eq!(config.api_url, "https://api.test");
    }

    #[test]
    fn zero_timeout_is_rejected() {
        assert!(Config::from_lookup(lookup(&[("MCP_SERVER_API_TIMEOUT_MS", "0")])).is_err());
    }
}

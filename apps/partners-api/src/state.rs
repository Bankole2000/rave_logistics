use anyhow::Context;

use crate::config::Config;

/// Shared by every handler. Cheap to clone.
#[derive(Clone)]
pub struct AppState {
    /// HTTP client for calls to api. No service credentials yet (they come with M4).
    pub http: reqwest::Client,
    /// Base URL of api, without a trailing slash.
    pub api_url: String,
}

impl AppState {
    pub fn new(config: &Config) -> anyhow::Result<Self> {
        let http = reqwest::Client::builder()
            .timeout(config.api_timeout)
            .user_agent(concat!("partners-api/", env!("CARGO_PKG_VERSION")))
            .build()
            .context("building the HTTP client for api")?;
        Ok(Self {
            http,
            api_url: config.api_url.clone(),
        })
    }
}

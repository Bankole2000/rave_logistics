//! mcp-server: Model Context Protocol tools for AI agents acting for customers or staff (S-16).
//! It owns no data: tools call api, so business rules stay in one place. For now it has one
//! tool, `platform_status`; agent connections and scopes (R-31) come with M6.

pub mod config;

use std::time::Duration;

use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use rmcp::{
    ServerHandler,
    model::{ServerCapabilities, ServerConfig, Tool},
    tool, tool_handler, tool_router,
    transport::streamable_http_server::{
        StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
    },
};
use serde::{Deserialize, Serialize};
use tower_http::trace::TraceLayer;
use tracing_subscriber::{EnvFilter, fmt, prelude::*};

use crate::config::LogFormat;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Ok,
    Unavailable,
}

/// What `platform_status` returns.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PlatformStatus {
    /// `ok` when api answers its health check with 200.
    pub api: Status,
    /// api's database status, when api answered.
    pub database: Option<Status>,
    /// api's version, when api answered.
    pub api_version: Option<String>,
}

/// api's `GET /health` body (packages/api-contract, `Health`).
#[derive(Debug, Deserialize)]
struct ApiHealth {
    database: Status,
    version: String,
}

/// Calls api. Cheap to clone.
#[derive(Clone)]
pub struct ApiClient {
    http: reqwest::Client,
    /// Base URL of api, without a trailing slash.
    api_url: String,
}

impl ApiClient {
    pub fn new(api_url: &str, timeout: Duration) -> anyhow::Result<Self> {
        let http = reqwest::Client::builder()
            .timeout(timeout)
            .user_agent(concat!("mcp-server/", env!("CARGO_PKG_VERSION")))
            .build()?;
        Ok(Self {
            http,
            api_url: api_url.trim_end_matches('/').to_owned(),
        })
    }

    /// api's health, as `platform_status` reports it. Never fails: an unreachable api is
    /// `unavailable`.
    pub async fn platform_status(&self) -> PlatformStatus {
        let unavailable = PlatformStatus {
            api: Status::Unavailable,
            database: None,
            api_version: None,
        };
        let res = match self
            .http
            .get(format!("{}/health", self.api_url))
            .send()
            .await
        {
            Ok(res) => res,
            Err(err) => {
                tracing::warn!(error = %err, "api unreachable");
                return unavailable;
            }
        };
        let ok = res.status() == reqwest::StatusCode::OK;
        match res.json::<ApiHealth>().await {
            Ok(health) => PlatformStatus {
                api: if ok { Status::Ok } else { Status::Unavailable },
                database: Some(health.database),
                api_version: Some(health.version),
            },
            Err(err) => {
                tracing::warn!(error = %err, "api health answer unreadable");
                unavailable
            }
        }
    }
}

/// The MCP server: one instance per MCP session.
#[derive(Clone)]
pub struct McpServer {
    api: ApiClient,
}

#[tool_router]
impl McpServer {
    pub fn new(api: ApiClient) -> Self {
        Self { api }
    }

    #[tool(
        name = "platform_status",
        description = "Whether the Rave Connect Logistics platform is working: the core api's status, its database status and its version."
    )]
    async fn platform_status(&self) -> rmcp::handler::server::wrapper::Json<PlatformStatus> {
        rmcp::handler::server::wrapper::Json(self.api.platform_status().await)
    }
}

#[tool_handler]
impl ServerHandler for McpServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
    }
}

/// Every tool's definition (name, description, input and output schema), sorted by name: the
/// snapshot committed in packages/mcp-contract/tools.json.
pub fn tools() -> Vec<Tool> {
    let mut tools = McpServer::tool_router().list_all();
    tools.sort_by(|a, b| a.name.cmp(&b.name));
    tools
}

/// The HTTP app: MCP over streamable HTTP at `/mcp`, and `GET /health`.
pub fn app(api: ApiClient) -> Router {
    let factory_api = api.clone();
    let mcp: StreamableHttpService<McpServer, LocalSessionManager> = StreamableHttpService::new(
        move || Ok(McpServer::new(factory_api.clone())),
        Default::default(),
        StreamableHttpServerConfig::default(),
    );
    Router::new()
        .route("/health", get(health))
        .with_state(api)
        .nest_service("/mcp", mcp)
        .layer(TraceLayer::new_for_http())
}

/// Same shape as api's health (M0 wave contract, Health).
#[derive(Debug, Serialize)]
pub struct Health {
    /// `ok` only when every dependency is `ok`.
    pub status: Status,
    pub api: Status,
    /// The mcp-server crate version.
    pub version: &'static str,
}

async fn health(State(api): State<ApiClient>) -> (StatusCode, Json<Health>) {
    let status = api.platform_status().await.api;
    let code = match status {
        Status::Ok => StatusCode::OK,
        Status::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
    };
    (
        code,
        Json(Health {
            status,
            api: status,
            version: env!("CARGO_PKG_VERSION"),
        }),
    )
}

/// Logs go to stdout. The level comes from `RUST_LOG` (default `info`). Never log secrets,
/// tokens or personal data (TECHNICAL.md, Security and privacy).
pub fn init_telemetry(format: LogFormat) {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let registry = tracing_subscriber::registry().with(filter);
    match format {
        LogFormat::Json => registry.with(fmt::layer().json()).init(),
        LogFormat::Pretty => registry.with(fmt::layer()).init(),
    }
}

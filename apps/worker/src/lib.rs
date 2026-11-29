//! worker: runs background jobs from Redis queues fed by the PostgreSQL outbox (ADR-007), and
//! serves its health check and the jobs dashboard.

pub mod config;
pub mod jobs;
pub mod outbox;

use std::time::Duration;

use apalis_board_api::{
    framework::{ApiBuilder, RegisterRoute},
    ui::ServeUI,
};
use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use serde::Serialize;
use sqlx::PgPool;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{EnvFilter, fmt, prelude::*};

use crate::{config::LogFormat, jobs::PingStorage};

/// What the HTTP handlers need.
#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    /// A client, not a connection: the health check opens its own short-lived connection, so a
    /// Redis outage shows as `unavailable` instead of a hung request.
    pub redis: redis::Client,
}

/// The HTTP app: `GET /health`, and the jobs dashboard (`/` and `/api/v1`) when `ping` is given.
pub fn app(state: AppState, dashboard: Option<PingStorage>) -> Router {
    let mut router = Router::new()
        .route("/health", get(health))
        .with_state(state);
    if let Some(ping) = dashboard {
        // The dashboard's web UI calls its API under /api/v1.
        let api = ApiBuilder::new(Router::new())
            .register(jobs::PING, ping)
            .build();
        router = router.nest("/api/v1", api).fallback_service(ServeUI::new());
    }
    router.layer(TraceLayer::new_for_http())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Ok,
    Unavailable,
}

/// Same shape as api's health (M0 wave contract, Health).
#[derive(Debug, Serialize)]
pub struct Health {
    /// `ok` only when every dependency is `ok`.
    pub status: Status,
    pub database: Status,
    pub redis: Status,
    /// The worker crate version.
    pub version: &'static str,
}

const CHECK_TIMEOUT: Duration = Duration::from_secs(2);

async fn health(State(state): State<AppState>) -> (StatusCode, Json<Health>) {
    let (database, redis) = tokio::join!(check_database(&state.db), check_redis(&state.redis));
    let ok = database == Status::Ok && redis == Status::Ok;
    let body = Health {
        status: if ok { Status::Ok } else { Status::Unavailable },
        database,
        redis,
        version: env!("CARGO_PKG_VERSION"),
    };
    let code = if ok {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (code, Json(body))
}

async fn check_database(db: &PgPool) -> Status {
    match tokio::time::timeout(CHECK_TIMEOUT, sqlx::query("SELECT 1").execute(db)).await {
        Ok(Ok(_)) => Status::Ok,
        Ok(Err(err)) => {
            tracing::warn!(error = %err, "health check: database unavailable");
            Status::Unavailable
        }
        Err(_) => {
            tracing::warn!("health check: database timed out");
            Status::Unavailable
        }
    }
}

async fn check_redis(client: &redis::Client) -> Status {
    let ping = async {
        let mut conn = client.get_multiplexed_async_connection().await?;
        redis::cmd("PING").query_async::<String>(&mut conn).await
    };
    match tokio::time::timeout(CHECK_TIMEOUT, ping).await {
        Ok(Ok(_)) => Status::Ok,
        Ok(Err(err)) => {
            tracing::warn!(error = %err, "health check: Redis unavailable");
            Status::Unavailable
        }
        Err(_) => {
            tracing::warn!("health check: Redis timed out");
            Status::Unavailable
        }
    }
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

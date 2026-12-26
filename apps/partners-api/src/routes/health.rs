use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
};
use serde::Serialize;
use utoipa::ToSchema;

use crate::{REQUEST_ID_HEADER, state::AppState};

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Ok,
    Unavailable,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Health {
    /// `ok` only when every dependency is `ok`.
    pub status: Status,
    /// `ok` when api's own `GET /health` answers 200.
    pub api: Status,
    /// The partners-api crate version.
    #[schema(example = "0.1.0")]
    pub version: &'static str,
}

/// Reports whether partners-api and the api it relies on are working.
#[utoipa::path(
    get,
    path = "/health",
    tag = "health",
    responses(
        (status = OK, description = "partners-api and api are working", body = Health),
        (status = SERVICE_UNAVAILABLE, description = "api can't be reached or reports itself unhealthy", body = Health),
    ),
)]
pub async fn health(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> (StatusCode, Json<Health>) {
    let mut request = state.http.get(format!("{}/health", state.api_url));
    // Pass the request ID on, so api's logs for this check can be matched with ours.
    if let Some(id) = headers.get(REQUEST_ID_HEADER) {
        request = request.header(REQUEST_ID_HEADER, id);
    }
    let api = match request.send().await {
        Ok(res) if res.status() == reqwest::StatusCode::OK => Status::Ok,
        Ok(res) => {
            tracing::warn!(status = %res.status(), "health check: api reports itself unhealthy");
            Status::Unavailable
        }
        Err(err) => {
            tracing::warn!(error = %err, "health check: api unreachable");
            Status::Unavailable
        }
    };
    let (code, status) = match api {
        Status::Ok => (StatusCode::OK, Status::Ok),
        Status::Unavailable => (StatusCode::SERVICE_UNAVAILABLE, Status::Unavailable),
    };
    let body = Health {
        status,
        api,
        version: env!("CARGO_PKG_VERSION"),
    };
    (code, Json(body))
}

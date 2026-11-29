//! worker's HTTP app: health in each state, and the jobs dashboard.

use std::time::Duration;

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::{PgPool, postgres::PgPoolOptions};
use tower::ServiceExt;
use worker::{AppState, jobs};

fn redis_url() -> String {
    std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:16382".to_owned())
}

/// Nothing listens on port 1.
const DEAD_REDIS: &str = "redis://127.0.0.1:1";

async fn get(app: Router, path: &str) -> (StatusCode, String) {
    let res = app
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&body).into_owned())
}

async fn health(state: AppState) -> (StatusCode, Value) {
    let (status, body) = get(worker::app(state, None), "/health").await;
    (status, serde_json::from_str(&body).unwrap())
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn health_is_ok_when_database_and_redis_are_up(db: PgPool) {
    let redis = redis::Client::open(redis_url()).unwrap();
    let (status, body) = health(AppState { db, redis }).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ok");
    assert_eq!(body["database"], "ok");
    assert_eq!(body["redis"], "ok");
    assert_eq!(body["version"], env!("CARGO_PKG_VERSION"));
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn health_reports_redis_unavailable(db: PgPool) {
    let redis = redis::Client::open(DEAD_REDIS).unwrap();
    let (status, body) = health(AppState { db, redis }).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["status"], "unavailable");
    assert_eq!(body["database"], "ok");
    assert_eq!(body["redis"], "unavailable");
}

#[tokio::test]
async fn health_reports_the_database_unavailable() {
    let db = PgPoolOptions::new()
        .acquire_timeout(Duration::from_secs(1))
        .connect_lazy("postgres://postgres@127.0.0.1:1/rave")
        .unwrap();
    let redis = redis::Client::open(redis_url()).unwrap();
    let (status, body) = health(AppState { db, redis }).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["database"], "unavailable");
    assert_eq!(body["redis"], "ok");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_dashboard_serves_its_ui_and_api(db: PgPool) {
    let redis = redis::Client::open(redis_url()).unwrap();
    let conn = apalis_redis::connect(redis_url()).await.unwrap();
    let ping = jobs::ping_storage(conn, jobs::PING);
    let app = worker::app(AppState { db, redis }, Some(ping));

    let (status, html) = get(app.clone(), "/").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        html.contains("<html") || html.contains("<!DOCTYPE"),
        "serves the web UI"
    );

    let (status, body) = get(app, "/api/v1/queues").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(serde_json::from_str::<Value>(&body).is_ok());
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn without_the_dashboard_only_health_is_served(db: PgPool) {
    let redis = redis::Client::open(redis_url()).unwrap();
    let (status, _) = get(worker::app(AppState { db, redis }, None), "/api/v1/queues").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

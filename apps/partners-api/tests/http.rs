//! partners-api over HTTP, against a stub api on a local port.

use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Request, StatusCode},
    routing::get,
};
use http_body_util::BodyExt;
use partners_api::{config::Config, state::AppState};
use serde_json::Value;
use tokio::net::TcpListener;
use tower::ServiceExt;

/// Starts a stub api whose `/health` answers `status`, and returns its base URL.
async fn stub_api(status: StatusCode) -> String {
    let app = Router::new().route(
        "/health",
        get(move |headers: HeaderMap| async move {
            // Echo the request ID, so tests can see partners-api passed it on.
            let id = headers
                .get("x-request-id")
                .and_then(|v| v.to_str().ok())
                .unwrap_or_default()
                .to_owned();
            (status, [("x-seen-request-id", id)], "{}")
        }),
    );
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{addr}")
}

/// A base URL nothing listens on.
async fn dead_api() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);
    format!("http://{addr}")
}

fn app(api_url: &str) -> Router {
    let config = Config::from_lookup(|key| match key {
        "API_URL" => Some(api_url.to_owned()),
        "PARTNERS_API_API_TIMEOUT_MS" => Some("1000".to_owned()),
        _ => None,
    })
    .unwrap();
    partners_api::app(AppState::new(&config).unwrap(), &config)
}

async fn call(
    app: Router,
    path: &str,
    request_id: Option<&str>,
) -> (StatusCode, HeaderMap, String) {
    let mut req = Request::get(path);
    if let Some(id) = request_id {
        req = req.header("x-request-id", id);
    }
    let res = app.oneshot(req.body(Body::empty()).unwrap()).await.unwrap();
    let (status, headers) = (res.status(), res.headers().clone());
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, headers, String::from_utf8_lossy(&body).into_owned())
}

fn json(body: &str) -> Value {
    serde_json::from_str(body).unwrap()
}

#[tokio::test]
async fn health_is_ok_when_api_is_healthy() {
    let api = stub_api(StatusCode::OK).await;
    let (status, _, body) = call(app(&api), "/health", None).await;
    assert_eq!(status, StatusCode::OK);
    let body = json(&body);
    assert_eq!(body["status"], "ok");
    assert_eq!(body["api"], "ok");
    assert_eq!(body["version"], env!("CARGO_PKG_VERSION"));
}

#[tokio::test]
async fn health_is_unavailable_when_api_reports_itself_unhealthy() {
    let api = stub_api(StatusCode::SERVICE_UNAVAILABLE).await;
    let (status, _, body) = call(app(&api), "/health", None).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    let body = json(&body);
    assert_eq!(body["status"], "unavailable");
    assert_eq!(body["api"], "unavailable");
}

#[tokio::test]
async fn health_is_unavailable_when_api_is_unreachable() {
    let api = dead_api().await;
    let (status, _, body) = call(app(&api), "/health", None).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(json(&body)["api"], "unavailable");
}

#[tokio::test]
async fn every_response_has_a_request_id_and_a_sent_one_is_kept() {
    let api = stub_api(StatusCode::OK).await;
    let (_, headers, _) = call(app(&api), "/health", None).await;
    assert!(!headers["x-request-id"].is_empty());

    let (_, headers, _) = call(app(&api), "/health", Some("partner-req-42")).await;
    assert_eq!(headers["x-request-id"], "partner-req-42");
}

#[tokio::test]
async fn unknown_routes_get_the_standard_error_body() {
    let api = stub_api(StatusCode::OK).await;
    let (status, headers, body) = call(app(&api), "/nope", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(headers.contains_key("x-request-id"));
    let body = json(&body);
    assert_eq!(body["error"]["code"], "not_found");
    assert!(body["error"]["message"].as_str().unwrap().contains("/nope"));
}

#[tokio::test]
async fn the_docs_page_and_openapi_document_are_served() {
    let api = stub_api(StatusCode::OK).await;
    let (status, _, html) = call(app(&api), "/docs", None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("./openapi.json"));

    let (status, _, body) = call(app(&api), "/openapi.json", None).await;
    assert_eq!(status, StatusCode::OK);
    let doc = json(&body);
    assert_eq!(doc["info"]["version"], env!("CARGO_PKG_VERSION"));
    assert!(doc["paths"]["/health"]["get"].is_object());
}

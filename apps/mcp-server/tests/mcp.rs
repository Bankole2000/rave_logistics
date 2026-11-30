//! mcp-server end to end: a real MCP client over streamable HTTP, against a stub api.

use std::time::Duration;

use axum::{Router, http::StatusCode, routing::get};
use mcp_server::ApiClient;
use rmcp::{
    ServiceExt,
    model::{CallToolRequestParams, ClientConfig},
    transport::StreamableHttpClientTransport,
};
use serde_json::{Value, json};
use tokio::net::TcpListener;

/// Serves `app` on a local port and returns its base URL.
async fn serve(app: Router) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{addr}")
}

/// A stub api whose `/health` answers `status` with api's health shape.
async fn stub_api(status: StatusCode) -> String {
    let database = if status == StatusCode::OK {
        "ok"
    } else {
        "unavailable"
    };
    let body = json!({ "status": database, "database": database, "version": "9.9.9" }).to_string();
    serve(Router::new().route("/health", get(move || async move { (status, body) }))).await
}

/// A base URL nothing listens on.
async fn dead_api() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);
    format!("http://{addr}")
}

async fn mcp_server(api_url: &str) -> String {
    let api = ApiClient::new(api_url, Duration::from_secs(1)).unwrap();
    serve(mcp_server::app(api)).await
}

/// Calls `platform_status` through a real MCP client and returns its structured result.
async fn call_platform_status(server: &str) -> Value {
    let transport = StreamableHttpClientTransport::from_uri(format!("{server}/mcp"));
    let client = ClientConfig::default()
        .serve(transport)
        .await
        .expect("MCP client connects");

    let tools = client.list_all_tools().await.expect("list tools");
    assert!(
        tools.iter().any(|t| t.name == "platform_status"),
        "platform_status is listed"
    );

    let result = client
        .call_tool(CallToolRequestParams::new("platform_status"))
        .await
        .expect("call platform_status");
    client.cancel().await.ok();
    result
        .structured_content
        .expect("platform_status returns structured content")
}

#[tokio::test]
async fn platform_status_reports_a_healthy_api() {
    let server = mcp_server(&stub_api(StatusCode::OK).await).await;
    let status = call_platform_status(&server).await;
    assert_eq!(status["api"], "ok");
    assert_eq!(status["database"], "ok");
    assert_eq!(status["api_version"], "9.9.9");
}

#[tokio::test]
async fn platform_status_reports_an_unhealthy_api() {
    let server = mcp_server(&stub_api(StatusCode::SERVICE_UNAVAILABLE).await).await;
    let status = call_platform_status(&server).await;
    assert_eq!(status["api"], "unavailable");
    assert_eq!(status["database"], "unavailable");
}

#[tokio::test]
async fn platform_status_reports_an_unreachable_api() {
    let server = mcp_server(&dead_api().await).await;
    let status = call_platform_status(&server).await;
    assert_eq!(status["api"], "unavailable");
    assert!(status["database"].is_null());
}

#[tokio::test]
async fn health_follows_api() {
    let http = reqwest::Client::new();

    let up = mcp_server(&stub_api(StatusCode::OK).await).await;
    let res = http.get(format!("{up}/health")).send().await.unwrap();
    assert_eq!(res.status(), reqwest::StatusCode::OK);
    let body: Value = res.json().await.unwrap();
    assert_eq!(body["status"], "ok");
    assert_eq!(body["api"], "ok");
    assert_eq!(body["version"], env!("CARGO_PKG_VERSION"));

    let down = mcp_server(&dead_api().await).await;
    let res = http.get(format!("{down}/health")).send().await.unwrap();
    assert_eq!(res.status(), reqwest::StatusCode::SERVICE_UNAVAILABLE);
    let body: Value = res.json().await.unwrap();
    assert_eq!(body["api"], "unavailable");
}

#[test]
fn the_tool_snapshot_lists_platform_status_with_schemas() {
    let tools = serde_json::to_value(mcp_server::tools()).unwrap();
    let tool = tools
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "platform_status")
        .expect("platform_status in the snapshot");
    assert!(tool["description"].as_str().unwrap().contains("api"));
    assert!(tool["inputSchema"].is_object());
    assert!(
        tool["outputSchema"].is_object(),
        "the structured output is described"
    );
}

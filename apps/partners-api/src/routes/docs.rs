//! The developer docs (S-15): for now one page rendering the OpenAPI reference, and the OpenAPI
//! document it reads. Neither is part of the API itself, so they are not in the document.

use axum::{
    Json,
    http::header,
    response::{Html, IntoResponse},
};

/// The Scalar API reference build the page loads. Pinned, so the page can't change under us;
/// bump it deliberately.
const SCALAR_VERSION: &str = "1.85.0";

/// `GET /docs`: the API reference, rendered in the browser from `/openapi.json`.
pub async fn page() -> impl IntoResponse {
    (
        [(header::CACHE_CONTROL, "no-cache")],
        Html(format!(
            r#"<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>Rave Connect Logistics Partner API reference</title>
  </head>
  <body>
    <noscript>The reference needs JavaScript. The OpenAPI document is at <a href="./openapi.json">openapi.json</a>.</noscript>
    <div id="app"></div>
    <script src="https://cdn.jsdelivr.net/npm/@scalar/api-reference@{SCALAR_VERSION}"></script>
    <script>Scalar.createApiReference('#app', {{ url: './openapi.json' }})</script>
  </body>
</html>
"#
        )),
    )
}

/// `GET /openapi.json`: the same document as packages/partners-api-contract/openapi.json.
pub async fn openapi_json() -> impl IntoResponse {
    Json(crate::openapi())
}

use axum::{body::Body, http::Request, middleware::from_fn, routing::get, Router};
use tower::ServiceExt;

use super::add_server_timing;

async fn call(path: &str) -> axum::response::Response {
    Router::new()
        .route("/api/ping", get(|| async { "ok" }))
        .route("/page", get(|| async { "ok" }))
        .layer(from_fn(add_server_timing))
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap()
}

#[tokio::test]
async fn an_api_response_carries_the_app_duration_in_milliseconds() {
    let response = call("/api/ping").await;

    let value = response.headers()["server-timing"].to_str().unwrap();
    let milliseconds: f64 = value.strip_prefix("app;dur=").unwrap().parse().unwrap();
    assert!(milliseconds >= 0.0);
}

#[tokio::test]
async fn a_page_response_has_no_server_timing() {
    let response = call("/page").await;

    assert!(response.headers().get("server-timing").is_none());
}

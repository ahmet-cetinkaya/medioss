//! The `Server-Timing` header on API responses (spec 0013, measures only).
//!
//! Added only when `MEDIOSS_PERF_TIMING=1`, so a performance run reads the
//! server time of each call instead of guessing it from the client.

use std::time::Instant;

use axum::{
    extract::Request,
    http::{header::HeaderName, HeaderValue},
    middleware::Next,
    response::Response,
};

const SERVER_TIMING: HeaderName = HeaderName::from_static("server-timing");
const API_PREFIX: &str = "/api/";

/// Time from the request reaching this layer to the response leaving it.
pub async fn add_server_timing(request: Request, next: Next) -> Response {
    let is_api = request.uri().path().starts_with(API_PREFIX);
    let started = Instant::now();
    let mut response = next.run(request).await;
    if is_api {
        let milliseconds = started.elapsed().as_secs_f64() * 1000.0;
        if let Ok(value) = HeaderValue::from_str(&format!("app;dur={milliseconds:.2}")) {
            response.headers_mut().insert(SERVER_TIMING, value);
        }
    }
    response
}

#[cfg(test)]
#[path = "server_timing.tests.rs"]
mod tests;

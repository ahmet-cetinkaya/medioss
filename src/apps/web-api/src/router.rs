//! HTTP routing: JSON API under `/api`, everything else served from the
//! static directory (absent in dev until the frontend build lands).

use axum::{
    http::{header, HeaderValue, StatusCode},
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::{
    compression::{
        predicate::{DefaultPredicate, NotForContentType, Predicate},
        CompressionLayer,
    },
    services::{ServeDir, ServeFile},
};
use tower_sessions::{Expiry, SessionManagerLayer};

use crate::{
    card_images::{shrink_for_cards, CardImages},
    config::{CompressionMode, PerfTiming},
    content_security_policy::{apply_content_security_policy, ContentSecurityPolicyHeader},
    server_timing::add_server_timing,
    session::resolve_actor,
    state::AppState,
};

/// The UI build's page for an unknown address, served with status 404.
const NOT_FOUND_PAGE: &str = "404.html";

pub fn router(state: AppState) -> Router {
    // Without the page (dev, before the UI build) a miss stays a bare 404.
    let static_files = ServeDir::new(&state.config.static_dir)
        .not_found_service(ServeFile::new(state.config.static_dir.join(NOT_FOUND_PAGE)));
    let identity = identity_presentation::identity_router().with_state(state.identity.clone());

    let meditation = meditation_presentation::meditation_router(
        state.meditation.max_upload_bytes,
        state.meditation.max_cover_bytes,
    )
    .with_state(state.meditation.clone());
    let mood_tracker =
        mood_tracker_presentation::mood_tracker_router().with_state(state.mood_tracker.clone());
    let soundscape = soundscape_presentation::soundscape_router(state.soundscape.max_upload_bytes)
        .with_state(state.soundscape.clone());
    let portability =
        portability_presentation::router::router().with_state(state.portability.clone());
    let articles = articles_presentation::articles_router(state.articles.max_upload_bytes)
        .with_state(state.articles.clone());

    let api = Router::new()
        .route("/health", get(health))
        .route("/meta", get(meta))
        .merge(identity)
        .merge(meditation)
        .merge(mood_tracker)
        .merge(soundscape)
        .merge(portability)
        .merge(articles)
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            resolve_actor,
        ))
        .layer(axum::middleware::from_fn_with_state(
            CardImages::default(),
            shrink_for_cards,
        ))
        .fallback(unknown_api_route);

    let app = Router::new()
        .nest("/api", api)
        .layer(session_layer(&state))
        .route(
            "/admin/{*rest}",
            get({
                let static_dir = state.config.static_dir.clone();
                move |path: axum::extract::Path<String>| async move {
                    let page = if path.split('/').next() == Some("meditations") {
                        "admin/meditations/index.html"
                    } else if path.split('/').next() == Some("soundscape") {
                        "admin/soundscape/index.html"
                    } else if path.split('/').next() == Some("articles") {
                        "admin/articles/index.html"
                    } else {
                        "admin/index.html"
                    };
                    serve_static_file(&static_dir, page).await
                }
            }),
        )
        .route(
            "/articles/{*rest}",
            get({
                let static_dir = state.config.static_dir.clone();
                move || async move { serve_static_file(&static_dir, "articles/index.html").await }
            }),
        )
        .route(
            "/player/{*rest}",
            get({
                let static_dir = state.config.static_dir.clone();
                move || async move { serve_static_file(&static_dir, "player/index.html").await }
            }),
        )
        .fallback_service(static_files)
        .layer(axum::middleware::from_fn(cache_headers))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .with_state(state.clone());

    let app = match ContentSecurityPolicyHeader::for_static_dir(
        &state.config.static_dir,
        state.config.csp_mode,
    ) {
        Some(policy) => app.layer(axum::middleware::from_fn_with_state(
            policy,
            apply_content_security_policy,
        )),
        None => app,
    };

    let app = match state.config.perf_timing {
        PerfTiming::On => app.layer(axum::middleware::from_fn(add_server_timing)),
        PerfTiming::Off => app,
    };

    match state.config.compression {
        CompressionMode::On => app.layer(compression_layer()),
        CompressionMode::Off => app,
    }
}

/// Text compresses well; media, fonts and images are already compressed, and a
/// response with a `Content-Encoding` or a `Content-Range` (a ranged media
/// read) is left alone by the layer itself.
fn compression_layer() -> CompressionLayer<impl Predicate> {
    CompressionLayer::new().compress_when(
        DefaultPredicate::new()
            .and(NotForContentType::new("audio/"))
            .and(NotForContentType::new("video/"))
            .and(NotForContentType::new("font/")),
    )
}

/// Content-hashed assets that exist are immutable; everything else, a missing
/// asset included, is never stored, so a signed-in page or API answer cannot
/// come back from a cache (or from the back/forward cache) after sign-out.
async fn cache_headers(
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let immutable = request.uri().path().starts_with("/_astro/");
    let mut response = next.run(request).await;
    if !response.headers().contains_key("cache-control") {
        let found = response.status().is_success() || response.status() == StatusCode::NOT_MODIFIED;
        let value = if immutable && found {
            "public, max-age=31536000, immutable"
        } else {
            "no-store"
        };
        if let Ok(parsed) = value.parse() {
            response.headers_mut().insert("cache-control", parsed);
        }
    }
    response
}

fn session_layer(state: &AppState) -> SessionManagerLayer<tower_sessions_sqlx_store::SqliteStore> {
    let secure = state.config.session_cookie_secure;
    let cookie_name = if secure {
        "__Host-medioss-session"
    } else {
        "medioss-session"
    };
    if !secure {
        tracing::warn!(
            "session cookie Secure is disabled (LAN mode): using plain cookie name {cookie_name}"
        );
    }
    let timeout = time::Duration::seconds(state.config.session_timeout.as_secs() as i64);
    SessionManagerLayer::new((*state.session_store).clone())
        .with_name(cookie_name)
        .with_path("/")
        .with_http_only(true)
        .with_same_site(tower_sessions::cookie::SameSite::Strict)
        .with_secure(secure)
        .with_expiry(Expiry::OnInactivity(timeout))
}

async fn health() -> impl IntoResponse {
    (StatusCode::OK, Json(serde_json::json!({ "status": "ok" })))
}

/// Instance facts for the About screen: app name and version. Version comes
/// from the single source of truth (the binary's Cargo version); public on
/// purpose — it carries no user data.
async fn meta() -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(serde_json::json!({
            "name": "MediOSS",
            "version": env!("CARGO_PKG_VERSION"),
            "source": "https://github.com/ahmet-cetinkaya/medioss",
            "license": "AGPL-3.0-or-later",
        })),
    )
}

async fn unknown_api_route() -> impl IntoResponse {
    (
        StatusCode::NOT_FOUND,
        Json(serde_json::json!({ "error": "unknown api route" })),
    )
}

/// Serves one file from the static dir for the Admin SPA fallback.
async fn serve_static_file(
    static_dir: &std::path::Path,
    relative: &str,
) -> axum::response::Response {
    let full = static_dir.join(relative);
    match tokio::fs::read(&full).await {
        Ok(bytes) => {
            let content_type = match full.extension().and_then(|e| e.to_str()) {
                Some("html") => "text/html; charset=utf-8",
                Some("js") => "text/javascript; charset=utf-8",
                Some("css") => "text/css; charset=utf-8",
                Some("svg") => "image/svg+xml",
                _ => "application/octet-stream",
            };
            (
                StatusCode::OK,
                [(axum::http::header::CONTENT_TYPE, content_type)],
                bytes,
            )
                .into_response()
        }
        Err(_) => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

#[cfg(test)]
#[path = "router.tests.rs"]
mod tests;

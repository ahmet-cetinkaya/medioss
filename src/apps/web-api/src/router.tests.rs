use axum::{
    body::Body,
    http::{header, Request, Response, StatusCode},
    Router,
};
use tower::ServiceExt;

use crate::{
    config::{CompressionMode, CspMode, PerfTiming},
    router::router,
    test_support::{test_state, test_state_with_cookie_secure},
};

const ORIGIN: &str = "https://medioss.example";
const CREDENTIALS: &str = r#"{"email":"root@example.com","password":"correct-horse"}"#;

fn write_static(directory: &tempfile::TempDir, relative: &str, content: &str) {
    let path = directory.path().join(relative);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, content).unwrap();
}

async fn get(app: &Router, uri: &str) -> Response<Body> {
    app.clone()
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap()
}

async fn body_text(response: Response<Body>) -> String {
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    String::from_utf8(bytes.to_vec()).unwrap()
}

fn header_value<'a>(response: &'a Response<Body>, name: &str) -> &'a str {
    response.headers().get(name).unwrap().to_str().unwrap()
}

async fn post_credentials(app: &Router, uri: &str, setup_secret: Option<&str>) -> Response<Body> {
    let mut request = Request::post(uri)
        .header("origin", ORIGIN)
        .header("content-type", "application/json");
    if let Some(secret) = setup_secret {
        request = request.header("x-setup-secret", secret);
    }
    app.clone()
        .oneshot(request.body(Body::from(CREDENTIALS)).unwrap())
        .await
        .unwrap()
}

async fn login_set_cookie(app: &Router) -> String {
    let setup = post_credentials(app, "/api/identity/setup", Some("test-secret")).await;
    assert_eq!(setup.status(), StatusCode::CREATED);
    let login = post_credentials(app, "/api/identity/login", None).await;
    assert_eq!(login.status(), StatusCode::OK);
    header_value(&login, "set-cookie").to_owned()
}

#[tokio::test]
async fn health_reports_ok() {
    let (state, _directory) = test_state().await;
    let response = get(&router(state), "/api/health").await;

    assert_eq!(response.status(), StatusCode::OK);
    let body: serde_json::Value = serde_json::from_str(&body_text(response).await).unwrap();
    assert_eq!(body, serde_json::json!({ "status": "ok" }));
}

#[tokio::test]
async fn meta_reports_name_version_source_and_license() {
    let (state, _directory) = test_state().await;
    let response = get(&router(state), "/api/meta").await;

    assert_eq!(response.status(), StatusCode::OK);
    let body: serde_json::Value = serde_json::from_str(&body_text(response).await).unwrap();
    assert_eq!(body["name"], "MediOSS");
    assert_eq!(body["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(body["source"], "https://github.com/ahmet-cetinkaya/medioss");
    assert_eq!(body["license"], "AGPL-3.0-or-later");
}

#[tokio::test]
async fn unknown_api_route_returns_json_404() {
    let (state, _directory) = test_state().await;
    let response = get(&router(state), "/api/does-not-exist").await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let body: serde_json::Value = serde_json::from_str(&body_text(response).await).unwrap();
    assert_eq!(body, serde_json::json!({ "error": "unknown api route" }));
}

#[tokio::test]
async fn static_files_are_served_from_the_static_dir() {
    let (state, directory) = test_state().await;
    write_static(&directory, "hello.txt", "hello static");
    let response = get(&router(state), "/hello.txt").await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_text(response).await, "hello static");
}

#[tokio::test]
async fn missing_static_file_is_not_found() {
    let (state, _directory) = test_state().await;
    let response = get(&router(state), "/nope.txt").await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn unknown_address_serves_the_not_found_page_with_404() {
    let (state, directory) = test_state().await;
    write_static(&directory, "404.html", "<h1>Page not found</h1>");
    let response = get(&router(state), "/does-not-exist/").await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert!(header_value(&response, "content-type").starts_with("text/html"));
    assert_eq!(header_value(&response, "cache-control"), "no-store");
    assert_eq!(body_text(response).await, "<h1>Page not found</h1>");
}

#[tokio::test]
async fn astro_assets_are_immutable_and_everything_else_is_never_stored() {
    let (state, directory) = test_state().await;
    write_static(&directory, "_astro/app.js", "console.log(1)");
    write_static(&directory, "plain.txt", "x");
    let app = router(state);

    let hashed = get(&app, "/_astro/app.js").await;
    let plain = get(&app, "/plain.txt").await;
    let api = get(&app, "/api/health").await;

    assert_eq!(
        header_value(&hashed, "cache-control"),
        "public, max-age=31536000, immutable"
    );
    assert_eq!(header_value(&plain, "cache-control"), "no-store");
    assert_eq!(header_value(&api, "cache-control"), "no-store");
}

#[tokio::test]
async fn a_missing_astro_asset_is_never_stored() {
    let (state, _directory) = test_state().await;
    let app = router(state);

    let missing = get(&app, "/_astro/gone.js").await;

    assert_eq!(missing.status(), StatusCode::NOT_FOUND);
    assert_eq!(header_value(&missing, "cache-control"), "no-store");
}

#[tokio::test]
async fn a_missing_astro_asset_with_a_not_found_page_is_a_404_and_never_stored() {
    let (state, directory) = test_state().await;
    write_static(&directory, "404.html", "<h1>Page not found</h1>");
    let app = router(state);

    let missing = get(&app, "/_astro/gone.js").await;

    assert_eq!(missing.status(), StatusCode::NOT_FOUND);
    assert_eq!(header_value(&missing, "cache-control"), "no-store");
}

#[tokio::test]
async fn pages_and_the_sign_out_response_are_never_stored() {
    let (state, directory) = test_state().await;
    write_static(&directory, "index.html", PAGE);
    let app = router(state);

    let page = get(&app, "/").await;
    let sign_out = app
        .clone()
        .oneshot(
            Request::post("/api/identity/logout")
                .header("origin", ORIGIN)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(header_value(&page, "cache-control"), "no-store");
    assert_eq!(header_value(&sign_out, "cache-control"), "no-store");
}

#[tokio::test]
async fn responses_carry_nosniff() {
    let (state, directory) = test_state().await;
    write_static(&directory, "plain.txt", "x");
    let app = router(state);

    for uri in ["/api/health", "/api/unknown", "/plain.txt", "/missing"] {
        let response = get(&app, uri).await;
        assert_eq!(
            header_value(&response, "x-content-type-options"),
            "nosniff",
            "{uri}"
        );
    }
}

#[tokio::test]
async fn spa_fallbacks_serve_the_matching_index_page() {
    let (state, directory) = test_state().await;
    write_static(
        &directory,
        "admin/meditations/index.html",
        "admin-meditations",
    );
    write_static(
        &directory,
        "admin/soundscape/index.html",
        "admin-soundscape",
    );
    write_static(&directory, "admin/index.html", "admin-root");
    write_static(&directory, "player/index.html", "player-root");
    let app = router(state);

    let cases = [
        ("/admin/meditations/x", "admin-meditations"),
        ("/admin/soundscape/x", "admin-soundscape"),
        ("/admin/users", "admin-root"),
        ("/admin/meditationsfoo/x", "admin-root"),
        ("/player/x", "player-root"),
    ];
    for (uri, expected) in cases {
        let response = get(&app, uri).await;
        assert_eq!(response.status(), StatusCode::OK, "{uri}");
        assert_eq!(
            header_value(&response, "content-type"),
            "text/html; charset=utf-8",
            "{uri}"
        );
        assert_eq!(
            header_value(&response, "cache-control"),
            "no-store",
            "{uri}"
        );
        assert_eq!(body_text(response).await, expected, "{uri}");
    }
}

#[tokio::test]
async fn spa_fallback_without_its_page_is_a_plain_404() {
    let (state, _directory) = test_state().await;
    let app = router(state);

    for uri in ["/admin/users", "/player/x"] {
        let response = get(&app, uri).await;
        assert_eq!(response.status(), StatusCode::NOT_FOUND, "{uri}");
        assert_eq!(body_text(response).await, "not found", "{uri}");
    }
}

#[tokio::test]
async fn plain_session_cookie_when_secure_is_disabled() {
    let (state, _directory) = test_state_with_cookie_secure(false).await;
    let cookie = login_set_cookie(&router(state)).await;

    assert!(cookie.starts_with("medioss-session="), "{cookie}");
    assert!(cookie.contains("HttpOnly"), "{cookie}");
    assert!(cookie.contains("SameSite=Strict"), "{cookie}");
    assert!(cookie.contains("Path=/"), "{cookie}");
    assert!(!cookie.contains("Secure"), "{cookie}");
}

#[tokio::test]
async fn host_prefixed_secure_session_cookie_when_secure_is_enabled() {
    let (state, _directory) = test_state_with_cookie_secure(true).await;
    let cookie = login_set_cookie(&router(state)).await;

    assert!(cookie.starts_with("__Host-medioss-session="), "{cookie}");
    assert!(cookie.contains("HttpOnly"), "{cookie}");
    assert!(cookie.contains("SameSite=Strict"), "{cookie}");
    assert!(cookie.contains("Path=/"), "{cookie}");
    assert!(cookie.contains("Secure"), "{cookie}");
    assert!(!cookie.contains("Domain"), "{cookie}");
}

#[tokio::test]
async fn static_response_without_session_sets_no_cookie() {
    let (state, _directory) = test_state().await;
    let response = get(&router(state), "/api/health").await;

    assert!(response.headers().get(header::SET_COOKIE).is_none());
}

const POLICY_HEADER: &str = "content-security-policy";
const REPORT_ONLY_HEADER: &str = "content-security-policy-report-only";
// sha256 of "alert(1)", base64.
const INLINE_SCRIPT_HASH: &str = "'sha256-bhHHL3z2vDgxUt0W3dWQOrprscmda2Y5pLsLg4GF+pI='";
const PAGE: &str = "<html><script>alert(1)</script></html>";

async fn router_with_csp_mode(mode: CspMode) -> (Router, tempfile::TempDir) {
    let (mut state, directory) = test_state().await;
    write_static(&directory, "index.html", PAGE);
    write_static(&directory, "plain.txt", "x");
    let mut config = (*state.config).clone();
    config.csp_mode = mode;
    state.config = std::sync::Arc::new(config);
    (router(state), directory)
}

#[tokio::test]
async fn pages_carry_the_policy_with_the_hash_of_their_inline_script() {
    let (app, _directory) = router_with_csp_mode(CspMode::Enforced).await;

    let response = get(&app, "/").await;

    let policy = header_value(&response, POLICY_HEADER);
    assert!(
        policy.contains(&format!("script-src 'self' {INLINE_SCRIPT_HASH}")),
        "{policy}"
    );
    assert!(policy.contains("frame-ancestors 'none'"), "{policy}");
    assert!(response.headers().get(REPORT_ONLY_HEADER).is_none());
}

#[tokio::test]
async fn responses_that_are_not_pages_carry_no_policy() {
    let (app, _directory) = router_with_csp_mode(CspMode::Enforced).await;

    for uri in ["/api/health", "/plain.txt"] {
        let response = get(&app, uri).await;
        assert!(response.headers().get(POLICY_HEADER).is_none(), "{uri}");
    }
}

#[tokio::test]
async fn report_only_mode_sends_the_report_only_header_instead() {
    let (app, _directory) = router_with_csp_mode(CspMode::ReportOnly).await;

    let response = get(&app, "/").await;

    assert!(response.headers().get(POLICY_HEADER).is_none());
    assert!(header_value(&response, REPORT_ONLY_HEADER).contains("script-src"));
}

#[tokio::test]
async fn off_mode_sends_no_policy() {
    let (app, _directory) = router_with_csp_mode(CspMode::Off).await;

    let response = get(&app, "/").await;

    assert!(response.headers().get(POLICY_HEADER).is_none());
    assert!(response.headers().get(REPORT_ONLY_HEADER).is_none());
}

async fn router_with_perf_timing(timing: PerfTiming) -> (Router, tempfile::TempDir) {
    let (mut state, directory) = test_state().await;
    let mut config = (*state.config).clone();
    config.perf_timing = timing;
    state.config = std::sync::Arc::new(config);
    (router(state), directory)
}

#[tokio::test]
async fn server_timing_is_absent_by_default() {
    let (state, _directory) = test_state().await;
    let response = get(&router(state), "/api/health").await;

    assert!(response.headers().get("server-timing").is_none());
}

#[tokio::test]
async fn server_timing_is_sent_on_api_responses_when_switched_on() {
    let (app, _directory) = router_with_perf_timing(PerfTiming::On).await;
    let response = get(&app, "/api/health").await;

    assert!(header_value(&response, "server-timing").starts_with("app;dur="));
}

const TEXT: &str = "<html><body>a body long enough to be worth compressing, repeated repeated repeated repeated repeated repeated</body></html>";

async fn router_with_compression(mode: CompressionMode) -> (Router, tempfile::TempDir) {
    let (mut state, directory) = test_state().await;
    write_static(&directory, "index.html", TEXT);
    write_static(&directory, "_astro/app.js", &"console.log(1);".repeat(50));
    write_static(&directory, "tone.mp3", &"audio bytes ".repeat(50));
    let mut config = (*state.config).clone();
    config.compression = mode;
    state.config = std::sync::Arc::new(config);
    (router(state), directory)
}

async fn get_encoded(app: &Router, uri: &str, encoding: &str) -> Response<Body> {
    app.clone()
        .oneshot(
            Request::get(uri)
                .header(header::ACCEPT_ENCODING, encoding)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap()
}

#[tokio::test]
async fn pages_and_scripts_are_compressed_with_gzip_or_brotli() {
    let (app, _directory) = router_with_compression(CompressionMode::On).await;

    for uri in ["/", "/_astro/app.js"] {
        let gzip = get_encoded(&app, uri, "gzip").await;
        assert_eq!(header_value(&gzip, "content-encoding"), "gzip", "{uri}");
        let brotli = get_encoded(&app, uri, "br").await;
        assert_eq!(header_value(&brotli, "content-encoding"), "br", "{uri}");
    }
}

#[tokio::test]
async fn a_client_that_accepts_no_encoding_gets_the_plain_body() {
    let (app, _directory) = router_with_compression(CompressionMode::On).await;
    let response = get(&app, "/").await;

    assert!(response.headers().get("content-encoding").is_none());
    assert_eq!(body_text(response).await, TEXT);
}

#[tokio::test]
async fn audio_is_never_compressed() {
    let (app, _directory) = router_with_compression(CompressionMode::On).await;
    let response = get_encoded(&app, "/tone.mp3", "gzip, br").await;

    assert!(response.headers().get("content-encoding").is_none());
}

#[tokio::test]
async fn a_ranged_media_read_still_returns_the_requested_bytes() {
    let (app, _directory) = router_with_compression(CompressionMode::On).await;
    let response = app
        .clone()
        .oneshot(
            Request::get("/tone.mp3")
                .header(header::ACCEPT_ENCODING, "gzip, br")
                .header(header::RANGE, "bytes=0-4")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::PARTIAL_CONTENT);
    assert!(response.headers().get("content-encoding").is_none());
    assert_eq!(body_text(response).await, "audio");
}

#[tokio::test]
async fn a_response_that_is_already_encoded_is_not_compressed_again() {
    let app = Router::new()
        .route(
            "/encoded",
            axum::routing::get(|| async {
                (
                    [(header::CONTENT_ENCODING, "br")],
                    "already compressed already compressed already compressed",
                )
            }),
        )
        .layer(super::compression_layer());
    let response = get_encoded(&app, "/encoded", "gzip, br").await;

    assert_eq!(header_value(&response, "content-encoding"), "br");
}

#[tokio::test]
async fn switching_compression_off_sends_identity() {
    let (app, _directory) = router_with_compression(CompressionMode::Off).await;
    let response = get_encoded(&app, "/", "gzip, br").await;

    assert!(response.headers().get("content-encoding").is_none());
    assert_eq!(body_text(response).await, TEXT);
}

#[tokio::test]
async fn a_cover_is_served_card_sized_through_the_router() {
    let _lock = crate::image_normalization::NORMALIZATION_TEST_LOCK
        .lock()
        .await;
    let (state, _directory) = test_state().await;
    let app = router(state);
    let set_cookie = login_set_cookie(&app).await;
    let cookie = set_cookie.split(';').next().unwrap();
    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(2000, 1000)
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    let mut form = b"--card\r\ncontent-disposition: form-data; name=\"kind\"\r\n\r\nimage\r\n--card\r\ncontent-disposition: form-data; name=\"file\"; filename=\"c.png\"\r\n\r\n".to_vec();
    form.extend(png.into_inner());
    form.extend(b"\r\n--card--\r\n");
    let upload = Request::post("/api/articles/media")
        .header("origin", ORIGIN)
        .header("cookie", cookie)
        .header("content-type", "multipart/form-data; boundary=card")
        .header("content-length", form.len())
        .body(Body::from(form))
        .unwrap();
    let upload = app.clone().oneshot(upload).await.unwrap();
    assert_eq!(upload.status(), StatusCode::CREATED);
    let media: serde_json::Value = serde_json::from_str(&body_text(upload).await).unwrap();
    let address = format!("/api/articles/media/{}", media["id"]);

    // The second card read comes from memory and must look the same.
    for (uri, width) in [
        (format!("{address}?size=card"), 512),
        (format!("{address}?size=card"), 512),
        (address.clone(), 2000),
    ] {
        let read = Request::get(uri)
            .header("cookie", cookie)
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(read).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        assert_eq!(image::load_from_memory(&bytes).unwrap().width(), width);
    }
}

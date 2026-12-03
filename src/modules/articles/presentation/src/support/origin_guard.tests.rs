use super::*;
use axum::http::HeaderValue;

fn headers_with(value: Option<&str>) -> HeaderMap {
    let mut headers = HeaderMap::new();
    if let Some(value) = value {
        headers.insert("origin", HeaderValue::from_str(value).unwrap());
    }
    headers
}

#[test]
fn accepts_matching_origin_and_rejects_the_rest() {
    assert!(origin(
        headers_with(Some("https://medioss.example")),
        "https://medioss.example"
    )
    .is_ok());
    assert_eq!(
        origin(
            headers_with(Some("https://evil.example")),
            "https://medioss.example"
        )
        .unwrap_err(),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        origin(headers_with(None), "https://medioss.example").unwrap_err(),
        StatusCode::FORBIDDEN
    );
}

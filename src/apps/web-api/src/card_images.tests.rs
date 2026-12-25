use std::io::Cursor;

use axum::{
    body::{to_bytes, Body, Bytes},
    http::{header, Request, StatusCode},
    middleware::from_fn_with_state,
    routing::get,
    Router,
};
use tower::ServiceExt;

use super::{shrink_for_cards, CardImages};

fn png(width: u32, height: u32) -> Bytes {
    let mut bytes = Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(width, height)
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    Bytes::from(bytes.into_inner())
}

async fn call(status: StatusCode, content_type: &'static str, body: Bytes, uri: &str) -> Bytes {
    let response = Router::new()
        .route(
            "/cover",
            get(move || {
                let body = body.clone();
                async move { (status, [(header::CONTENT_TYPE, content_type)], body) }
            }),
        )
        .layer(from_fn_with_state(CardImages::default(), shrink_for_cards))
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), status);
    to_bytes(response.into_body(), usize::MAX).await.unwrap()
}

fn dimensions(bytes: &[u8]) -> (u32, u32) {
    let image = image::load_from_memory(bytes).unwrap();
    (image.width(), image.height())
}

#[tokio::test]
async fn a_card_request_gets_a_copy_that_fits_the_card() {
    let body = call(
        StatusCode::OK,
        "image/png",
        png(1500, 2000),
        "/cover?size=card",
    )
    .await;

    assert_eq!(dimensions(&body), (384, 512));
}

#[tokio::test]
async fn a_card_request_is_recognized_next_to_other_parameters() {
    let body = call(
        StatusCode::OK,
        "image/png",
        png(1500, 2000),
        "/cover?v=3&size=card",
    )
    .await;

    assert_eq!(dimensions(&body), (384, 512));
}

#[tokio::test]
async fn a_request_without_the_card_size_gets_the_original() {
    let original = png(1500, 2000);

    let body = call(StatusCode::OK, "image/png", original.clone(), "/cover").await;

    assert_eq!(body, original);
}

#[tokio::test]
async fn an_image_that_already_fits_is_not_enlarged() {
    let original = png(200, 100);

    let body = call(
        StatusCode::OK,
        "image/png",
        original.clone(),
        "/cover?size=card",
    )
    .await;

    assert_eq!(body, original);
}

#[tokio::test]
async fn an_unreadable_image_is_passed_on_as_it_is() {
    let original = Bytes::from_static(b"not an image");

    let body = call(
        StatusCode::OK,
        "image/png",
        original.clone(),
        "/cover?size=card",
    )
    .await;

    assert_eq!(body, original);
}

#[tokio::test]
async fn a_refused_request_stays_refused() {
    let original = png(1500, 2000);

    let body = call(
        StatusCode::NOT_FOUND,
        "image/png",
        original.clone(),
        "/cover?size=card",
    )
    .await;

    assert_eq!(body, original);
}

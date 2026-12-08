use crate::test_support::*;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use tower::ServiceExt;

const ARTICLE_ID: i64 = 1;
const FAVORITE_PATH: &str = "/articles/articles/1/favorite";

async fn app_with_two_articles() -> TestApp {
    let app = app();
    let (headers, body) = json(r#"{"name":"Uyku"}"#);
    call(
        &app,
        Some(admin_actor()),
        "POST",
        "/articles/categories",
        headers,
        body,
    )
    .await;
    for title in ["Sleep basics", "Breathing primer"] {
        let (headers, body) = json(&format!(
            r#"{{"title":"{title}","category_id":1,"body":""}}"#
        ));
        call(
            &app,
            Some(admin_actor()),
            "POST",
            "/articles/articles",
            headers,
            body,
        )
        .await;
    }
    app
}

async fn get_json(app: &TestApp, actor: Option<kernel::Actor>, path: &str) -> serde_json::Value {
    let (status, _, body) = call(app, actor, "GET", path, vec![], Body::empty()).await;
    assert_eq!(status, StatusCode::OK);
    serde_json::from_slice(&body).unwrap()
}

async fn put_favorite(app: &TestApp, actor: kernel::Actor) -> StatusCode {
    call(
        app,
        Some(actor),
        "PUT",
        FAVORITE_PATH,
        vec![],
        Body::empty(),
    )
    .await
    .0
}

#[tokio::test]
async fn a_favorite_marks_the_article_in_the_list_and_the_detail_only_for_its_user() {
    let app = app_with_two_articles().await;

    assert_eq!(
        put_favorite(&app, member_actor()).await,
        StatusCode::NO_CONTENT
    );
    // A repeat is the same success.
    assert_eq!(
        put_favorite(&app, member_actor()).await,
        StatusCode::NO_CONTENT
    );

    let mine = get_json(&app, Some(member_actor()), "/articles/articles").await;
    let flags: Vec<(i64, bool)> = mine
        .as_array()
        .unwrap()
        .iter()
        .map(|item| {
            (
                item["id"].as_i64().unwrap(),
                item["favorite"].as_bool().unwrap(),
            )
        })
        .collect();
    assert!(flags.contains(&(ARTICLE_ID, true)));
    assert!(flags.contains(&(2, false)));
    let detail = get_json(&app, Some(member_actor()), "/articles/articles/1").await;
    assert_eq!(detail["favorite"], true);

    let theirs = get_json(&app, Some(other_member_actor()), "/articles/articles/1").await;
    assert_eq!(theirs["favorite"], false);
}

#[tokio::test]
async fn the_favorite_filter_lists_only_the_callers_favorites() {
    let app = app_with_two_articles().await;
    put_favorite(&app, member_actor()).await;

    let mine = get_json(
        &app,
        Some(member_actor()),
        "/articles/articles?favorite=true",
    )
    .await;
    assert_eq!(mine.as_array().unwrap().len(), 1);
    assert_eq!(mine[0]["id"], ARTICLE_ID);
    assert_eq!(mine[0]["favorite"], true);

    let theirs = get_json(
        &app,
        Some(other_member_actor()),
        "/articles/articles?favorite=true",
    )
    .await;
    assert!(theirs.as_array().unwrap().is_empty());

    let narrowed = get_json(
        &app,
        Some(member_actor()),
        "/articles/articles?favorite=true&search=breathing",
    )
    .await;
    assert!(narrowed.as_array().unwrap().is_empty());
}

#[tokio::test]
async fn unfavorite_removes_the_flag_and_is_idempotent() {
    let app = app_with_two_articles().await;
    put_favorite(&app, member_actor()).await;

    for _ in 0..2 {
        let (status, _, _) = call(
            &app,
            Some(member_actor()),
            "DELETE",
            FAVORITE_PATH,
            vec![],
            Body::empty(),
        )
        .await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }

    let detail = get_json(&app, Some(member_actor()), "/articles/articles/1").await;
    assert_eq!(detail["favorite"], false);
}

#[tokio::test]
async fn an_unknown_article_is_not_found_for_both_verbs() {
    let app = app_with_two_articles().await;
    for method in ["PUT", "DELETE"] {
        let (status, _, _) = call(
            &app,
            Some(member_actor()),
            method,
            "/articles/articles/99/favorite",
            vec![],
            Body::empty(),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{method}");
    }
}

#[tokio::test]
async fn favoriting_needs_a_session_and_a_matching_origin() {
    let app = app_with_two_articles().await;

    let (status, _, _) = call(&app, None, "PUT", FAVORITE_PATH, vec![], Body::empty()).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    for method in ["PUT", "DELETE"] {
        let mut request = Request::builder()
            .method(method)
            .uri(FAVORITE_PATH)
            .header("origin", "https://evil.example")
            .body(Body::empty())
            .unwrap();
        request.extensions_mut().insert(member_actor());
        let response = app.router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN, "{method}");
    }
}

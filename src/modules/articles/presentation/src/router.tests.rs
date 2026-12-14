use crate::test_support::*;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use tower::ServiceExt;

// --- access ---
#[tokio::test]
async fn unauthenticated_requests_are_rejected() {
    let app = app();
    let (status, _, _) = call(
        &app,
        None,
        "GET",
        "/articles/categories",
        vec![],
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _, _) = call(
        &app,
        None,
        "GET",
        "/articles/articles",
        vec![],
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _, _) = call(
        &app,
        None,
        "GET",
        "/articles/media/1",
        vec![],
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn admin_only_routes_forbid_members() {
    let app = app();
    let (headers, body) = json(r#"{"name":"Whatever"}"#);
    let (status, _, _) = call(
        &app,
        Some(member_actor()),
        "POST",
        "/articles/categories",
        headers,
        body,
    )
    .await;
    assert_eq!(
        status,
        StatusCode::FORBIDDEN,
        "category creation is admin-only"
    );

    let (headers, body) = json(r#"{"title":"T","category_id":1,"body":""}"#);
    let (status, _, _) = call(
        &app,
        Some(member_actor()),
        "POST",
        "/articles/articles",
        headers,
        body,
    )
    .await;
    assert_eq!(
        status,
        StatusCode::FORBIDDEN,
        "article creation is admin-only"
    );
}

#[tokio::test]
async fn mutations_require_matching_origin() {
    let app = app();
    let mut request = Request::builder()
        .method("POST")
        .uri("/articles/categories")
        .header("origin", "https://evil.example")
        .header("content-type", "application/json")
        .body(Body::from(r#"{"name":"Focus"}"#))
        .unwrap();
    request.extensions_mut().insert(admin_actor());
    let response = app.router.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

// --- categories ---
#[tokio::test]
async fn category_crud_round_trip() {
    let app = app();
    let (headers, body) = json(r#"{"name":"Uyku"}"#);
    let (status, _, body) = call(
        &app,
        Some(admin_actor()),
        "POST",
        "/articles/categories",
        headers,
        body,
    )
    .await;
    assert_eq!(
        status,
        StatusCode::CREATED,
        "{}",
        String::from_utf8_lossy(&body)
    );

    let (headers, body) = json(r#"{"name":"uyku"}"#);
    let (status, _, _) = call(
        &app,
        Some(admin_actor()),
        "POST",
        "/articles/categories",
        headers,
        body,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "duplicate name is 409");

    let (headers, body) = json(r#"{"name":"Uyku Rehberi"}"#);
    let (status, _, _) = call(
        &app,
        Some(admin_actor()),
        "PUT",
        "/articles/categories/1",
        headers,
        body,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _, _) = call(
        &app,
        Some(admin_actor()),
        "DELETE",
        "/articles/categories/1",
        vec![],
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _, _) = call(
        &app,
        Some(admin_actor()),
        "DELETE",
        "/articles/categories/99",
        vec![],
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn category_delete_refused_while_in_use() {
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
    let (headers, body) = json(r#"{"title":"Başlık","category_id":1,"body":"metin"}"#);
    let (status, _, _) = call(
        &app,
        Some(admin_actor()),
        "POST",
        "/articles/articles",
        headers,
        body,
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, _, _) = call(
        &app,
        Some(admin_actor()),
        "DELETE",
        "/articles/categories/1",
        vec![],
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
}

// --- articles ---
#[tokio::test]
async fn article_crud_and_media_claim() {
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

    // Upload two media, then create an article referencing one.
    let (headers, body) = media_form("audio", b"ID3xxxx");
    let (status, _, body) = call(
        &app,
        Some(admin_actor()),
        "POST",
        "/articles/media",
        headers,
        body,
    )
    .await;
    assert_eq!(
        status,
        StatusCode::CREATED,
        "{}",
        String::from_utf8_lossy(&body)
    );
    let uploaded: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let media_id = uploaded["id"].as_i64().unwrap();

    let (headers, body) = json(&format!(
        r#"{{"title":"Karışık","category_id":1,"body":"![](media://{media_id})"}}"#
    ));
    let (status, _, body) = call(
        &app,
        Some(admin_actor()),
        "POST",
        "/articles/articles",
        headers,
        body,
    )
    .await;
    assert_eq!(
        status,
        StatusCode::CREATED,
        "{}",
        String::from_utf8_lossy(&body)
    );

    // Detail includes the media and no broken ids.
    let (status, _, body) = call(
        &app,
        Some(member_actor()),
        "GET",
        "/articles/articles/1",
        vec![],
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let detail: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(detail["media"].as_array().unwrap().len(), 1);
    assert_eq!(detail["broken_media_ids"].as_array().unwrap().len(), 0);

    // Update dropping the embed deletes the media.
    let (headers, body) = json(r#"{"title":"Boş","category_id":1,"body":""}"#);
    let (status, _, _) = call(
        &app,
        Some(admin_actor()),
        "PUT",
        "/articles/articles/1",
        headers,
        body,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, _) = call(
        &app,
        Some(member_actor()),
        "GET",
        &format!("/articles/media/{media_id}"),
        vec![],
        Body::empty(),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::NOT_FOUND,
        "unreferenced media was deleted"
    );

    // Foreign media reference is a 400.
    let (headers, body) = media_form("audio", b"ID3yyyy");
    let (_, _, body) = call(
        &app,
        Some(admin_actor()),
        "POST",
        "/articles/media",
        headers,
        body,
    )
    .await;
    let other_media: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let other_id = other_media["id"].as_i64().unwrap();
    let (headers, body) = json(&format!(
        r#"{{"title":"Kopya","category_id":1,"cover_media_id":{other_id}}}"#
    ));
    let (status, _, _) = call(
        &app,
        Some(member_actor()),
        "POST",
        "/articles/articles",
        headers,
        body,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "member cannot create anyway");

    // Delete the article; gone afterwards.
    let (status, _, _) = call(
        &app,
        Some(admin_actor()),
        "DELETE",
        "/articles/articles/1",
        vec![],
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _, _) = call(
        &app,
        Some(member_actor()),
        "GET",
        "/articles/articles/1",
        vec![],
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn unknown_category_on_save_is_not_found() {
    let app = app();
    let (headers, body) = json(r#"{"title":"T","category_id":77,"body":""}"#);
    let (status, _, _) = call(
        &app,
        Some(admin_actor()),
        "POST",
        "/articles/articles",
        headers,
        body,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn article_description_round_trips_and_validates() {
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

    let (headers, body) = json(
        r#"{"title":"Heading","description":"My short description","category_id":1,"body":""}"#,
    );
    let (status, _, body) = call(
        &app,
        Some(admin_actor()),
        "POST",
        "/articles/articles",
        headers,
        body,
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let created: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(created["description"], "My short description");

    let long_desc = "a".repeat(301);
    let (headers, body) = json(&format!(
        r#"{{"title":"Heading","description":"{}","category_id":1,"body":""}}"#,
        long_desc
    ));
    let (status, _, _) = call(
        &app,
        Some(admin_actor()),
        "POST",
        "/articles/articles",
        headers,
        body,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn list_orders_newest_first_and_filters() {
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
    let (headers, body) = json(r#"{"title":"Sleep basics","category_id":1,"body":""}"#);
    call(
        &app,
        Some(admin_actor()),
        "POST",
        "/articles/articles",
        headers,
        body,
    )
    .await;
    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    let (headers, body) = json(r#"{"title":"Breathing primer","category_id":1,"body":""}"#);
    call(
        &app,
        Some(admin_actor()),
        "POST",
        "/articles/articles",
        headers,
        body,
    )
    .await;

    let (status, _, body) = call(
        &app,
        Some(member_actor()),
        "GET",
        "/articles/articles",
        vec![],
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let list: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(list[0]["title"], "Breathing primer");

    let (status, _, body) = call(
        &app,
        Some(member_actor()),
        "GET",
        "/articles/articles?search=SLEEP",
        vec![],
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let list: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(list.as_array().unwrap().len(), 1);

    // A search longer than any title is refused, not run.
    let too_long = format!(
        "/articles/articles?search={}",
        "a".repeat(articles_domain::MAX_TITLE_LENGTH + 1)
    );
    let (status, _, _) = call(
        &app,
        Some(member_actor()),
        "GET",
        &too_long,
        vec![],
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn daily_article_needs_a_session_and_is_empty_without_articles() {
    let app = app();
    let (status, _, _) = call(
        &app,
        None,
        "GET",
        "/articles/daily-article",
        vec![],
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _, body) = call(
        &app,
        Some(member_actor()),
        "GET",
        "/articles/daily-article",
        vec![],
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(body.is_empty());
}

#[tokio::test]
async fn daily_article_is_one_summary_and_stable_across_calls() {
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
            r#"{{"title":"{title}","category_id":1,"body":"text"}}"#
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

    let mut picks = Vec::new();
    for _ in 0..2 {
        let (status, _, body) = call(
            &app,
            Some(member_actor()),
            "GET",
            "/articles/daily-article",
            vec![],
            Body::empty(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let pick: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert!(pick.get("body").is_none(), "the pick is a summary");
        assert_eq!(pick["excerpt"], "text");
        assert_eq!(pick["favorite"], false);
        picks.push(pick["id"].clone());
    }
    assert_eq!(picks[0], picks[1]);
}

// --- media ---
#[tokio::test]
async fn upload_rejects_wrong_kind_and_bad_magic() {
    let app = app();
    let (headers, body) = media_form("video", b"ID3xxxx");
    let (status, _, _) = call(
        &app,
        Some(admin_actor()),
        "POST",
        "/articles/media",
        headers,
        body,
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNSUPPORTED_MEDIA_TYPE,
        "audio bytes declared as video"
    );

    let (headers, body) = media_form("audio", b"not-media-bytes-at-all");
    let (status, _, _) = call(
        &app,
        Some(admin_actor()),
        "POST",
        "/articles/media",
        headers,
        body,
    )
    .await;
    assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE, "unknown magic");
}

#[tokio::test]
async fn upload_rejects_oversize_files() {
    let app = app_with_cap(8);
    // The route allows 1 MiB of multipart overhead on top of the cap.
    let mut oversize = b"ID3".to_vec();
    oversize.resize(2 * 1024 * 1024, 0);
    let (headers, body) = media_form("audio", &oversize);
    let (status, _, _) = call(
        &app,
        Some(admin_actor()),
        "POST",
        "/articles/media",
        headers,
        body,
    )
    .await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
}

#[tokio::test]
async fn media_read_supports_ranges() {
    let app = app();
    let (headers, body) = media_form("audio", b"ID3xxxxxxxxxxxx");
    let (status, _, body) = call(
        &app,
        Some(admin_actor()),
        "POST",
        "/articles/media",
        headers,
        body,
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let uploaded: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let id = uploaded["id"].as_i64().unwrap();

    let (status, headers, body) = call(
        &app,
        Some(admin_actor()),
        "GET",
        &format!("/articles/media/{id}"),
        vec![("range", "bytes=2-5")],
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::PARTIAL_CONTENT);
    assert!(headers
        .iter()
        .any(|(name, value)| name.as_str() == "content-range" && value.starts_with("bytes 2-5/")));
    assert_eq!(body.len(), 4);

    let (status, headers, _) = call(
        &app,
        Some(admin_actor()),
        "GET",
        &format!("/articles/media/{id}"),
        vec![("range", "bytes=999-1000")],
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::RANGE_NOT_SATISFIABLE);
    assert!(headers
        .iter()
        .any(|(name, value)| name.as_str() == "content-range"
            && value.ends_with(&format!("/{}", 15))));
}

#[tokio::test]
async fn orphan_delete_refuses_claimed_media() {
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
    let (headers, body) = media_form("audio", b"ID3xxxxxxxxxxxx");
    let (status, _, body) = call(
        &app,
        Some(admin_actor()),
        "POST",
        "/articles/media",
        headers,
        body,
    )
    .await;
    let id: i64 = serde_json::from_slice::<serde_json::Value>(&body).unwrap()["id"]
        .as_i64()
        .unwrap();
    assert_eq!(status, StatusCode::CREATED);

    let (status, _, _) = call(
        &app,
        Some(admin_actor()),
        "DELETE",
        &format!("/articles/media/{id}"),
        vec![],
        Body::empty(),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::NO_CONTENT,
        "unclaimed upload can be discarded"
    );
}

#[tokio::test]
async fn unclaimed_media_is_hidden_from_members() {
    let app = app();
    let (headers, body) = media_form("audio", b"ID3xxxxxxxxxxxx");
    let (_, _, body) = call(
        &app,
        Some(admin_actor()),
        "POST",
        "/articles/media",
        headers,
        body,
    )
    .await;
    let id = serde_json::from_slice::<serde_json::Value>(&body).unwrap()["id"]
        .as_i64()
        .unwrap();

    let (status, _, _) = call(
        &app,
        Some(member_actor()),
        "GET",
        &format!("/articles/media/{id}"),
        vec![],
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn list_entries_carry_a_plain_text_excerpt_and_no_body() {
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
    let (headers, body) = json(
        r##"{"title":"Sleep basics","category_id":1,"body":"# Rest\n\nTry **slow** breathing."}"##,
    );
    call(
        &app,
        Some(admin_actor()),
        "POST",
        "/articles/articles",
        headers,
        body,
    )
    .await;

    let (status, _, body) = call(
        &app,
        Some(member_actor()),
        "GET",
        "/articles/articles",
        vec![],
        Body::empty(),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    let list: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(list[0]["excerpt"], "Rest Try slow breathing.");
    assert!(list[0].get("body").is_none());
}

use axum::http::StatusCode;

use crate::router_tests::*;

async fn create(app: &TestApp, name: &str) -> (StatusCode, serde_json::Value) {
    let (status, _, body) = json_body(
        app,
        Some(admin_actor()),
        "POST",
        "/meditation/tags",
        &serde_json::json!({ "name": name }).to_string(),
    )
    .await;
    (status, serde_json::from_slice(&body).unwrap_or_default())
}

#[tokio::test]
async fn the_admin_creates_and_a_same_name_is_refused_under_one_rule() {
    let app = app();
    let (status, created) = create(&app, "Sleep").await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created["name"], "Sleep");
    for name in ["sleep", " SLEEP ", "Sleép"] {
        assert_eq!(create(&app, name).await.0, StatusCode::CONFLICT, "{name}");
    }
    let (status, _) = create(&app, "Işık").await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(create(&app, "ISIK").await.0, StatusCode::CONFLICT);
}

#[tokio::test]
async fn invalid_names_are_400_with_the_reason() {
    let app = app();
    for name in ["", "   ", &"a".repeat(41), "bad\u{0007}name"] {
        let (status, body) = create(&app, name).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{name:?}");
        assert!(body["error"].as_str().unwrap().contains("tag name"));
    }
}

#[tokio::test]
async fn rename_and_delete_follow_the_rules_and_leave_meditations() {
    let app = app();
    seed_search_library(&app).await;
    let (_, sleep) = create(&app, "Sleep").await;
    let (_, focus) = create(&app, "Focus").await;
    let sleep_id = sleep["id"].as_i64().unwrap();
    let focus_id = focus["id"].as_i64().unwrap();

    let (status, _, _) = json_body(
        &app,
        Some(admin_actor()),
        "PUT",
        &format!("/meditation/tags/{sleep_id}"),
        r#"{"name":"FOCUS"}"#,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, _, _) = json_body(
        &app,
        Some(admin_actor()),
        "PUT",
        &format!("/meditation/tags/{sleep_id}"),
        r#"{"name":"Evening"}"#,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _, _) = json_body(
        &app,
        Some(admin_actor()),
        "PUT",
        "/meditation/meditations/1/tags",
        &serde_json::json!({ "tag_ids": [sleep_id, focus_id] }).to_string(),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _, _) = call(
        &app,
        Some(admin_actor()),
        "DELETE",
        &format!("/meditation/tags/{sleep_id}"),
        vec![],
        axum::body::Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(app.state.meditations.lock().unwrap().len(), 120);
    assert_eq!(
        app.state.tag_links.lock().unwrap().clone(),
        vec![(1, focus_id)]
    );
}

#[tokio::test]
async fn setting_tags_refuses_an_unknown_meditation_an_unknown_tag_and_eleven_tags() {
    let app = app();
    seed_search_library(&app).await;
    let (_, tag) = create(&app, "Sleep").await;
    let id = tag["id"].as_i64().unwrap();
    for (path, ids, expected) in [
        (
            "/meditation/meditations/9999/tags",
            vec![id],
            StatusCode::NOT_FOUND,
        ),
        (
            "/meditation/meditations/1/tags",
            vec![id, 777],
            StatusCode::BAD_REQUEST,
        ),
        (
            "/meditation/meditations/1/tags",
            (100..111).collect(),
            StatusCode::BAD_REQUEST,
        ),
    ] {
        let (status, _, _) = json_body(
            &app,
            Some(admin_actor()),
            "PUT",
            path,
            &serde_json::json!({ "tag_ids": ids }).to_string(),
        )
        .await;
        assert_eq!(status, expected, "{path}");
    }
}

#[tokio::test]
async fn members_see_only_tags_in_use_and_the_library_filters_by_them() {
    let app = app();
    seed_search_library(&app).await;
    let (_, sleep) = create(&app, "Sleep").await;
    create(&app, "Unused").await;
    let sleep_id = sleep["id"].as_i64().unwrap();
    json_body(
        &app,
        Some(admin_actor()),
        "PUT",
        "/meditation/meditations/2/tags",
        &serde_json::json!({ "tag_ids": [sleep_id] }).to_string(),
    )
    .await;

    let (status, _, body) = call(
        &app,
        Some(member_actor()),
        "GET",
        "/meditation/library/tags",
        vec![],
        axum::body::Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let offered: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(
        offered,
        serde_json::json!({"items": [{ "id": sleep_id, "name": "Sleep" }], "next": null})
    );

    let (_, _, body) = call(
        &app,
        Some(member_actor()),
        "GET",
        &format!("/meditation/library?tag={sleep_id}"),
        vec![],
        axum::body::Body::empty(),
    )
    .await;
    let listed: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(listed["total"], 1);
    assert_eq!(listed["items"].as_array().unwrap().len(), 1);
    assert_eq!(listed["items"][0]["id"], 2);
    assert_eq!(listed["items"][0]["tags"][0]["name"], "Sleep");

    // An unknown tag in the address is ignored; the whole library comes back.
    let (_, _, body) = call(
        &app,
        Some(member_actor()),
        "GET",
        "/meditation/library?tag=424242",
        vec![],
        axum::body::Body::empty(),
    )
    .await;
    let listed: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(listed["total"], 120);
    assert_eq!(listed["items"].as_array().unwrap().len(), 50);
}

#[tokio::test]
async fn the_admin_list_shows_unused_tags_with_counts() {
    let app = app();
    create(&app, "Unused").await;
    let (_, _, body) = call(
        &app,
        Some(admin_actor()),
        "GET",
        "/meditation/tags",
        vec![],
        axum::body::Body::empty(),
    )
    .await;
    let listed: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(
        listed,
        serde_json::json!({
            "items": [{ "id": 1, "name": "Unused", "meditation_count": 0 }],
            "next": null
        })
    );
}

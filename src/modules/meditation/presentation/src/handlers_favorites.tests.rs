use axum::http::StatusCode;

use crate::router_tests::*;

async fn send(app: &TestApp, actor: Option<kernel::Actor>, method: &str, path: &str) -> StatusCode {
    json_body(app, actor, method, path, "").await.0
}

async fn put_favorite(app: &TestApp, actor: kernel::Actor, id: i64) -> StatusCode {
    send(
        app,
        Some(actor),
        "PUT",
        &format!("/meditation/{id}/favorite"),
    )
    .await
}

async fn list_favorites(app: &TestApp, actor: kernel::Actor) -> Vec<serde_json::Value> {
    let (status, _, body) = json_body(app, Some(actor), "GET", "/meditation/favorites", "").await;
    assert_eq!(status, StatusCode::OK);
    serde_json::from_slice(&body).unwrap()
}

async fn detail(app: &TestApp, actor: kernel::Actor, id: i64) -> serde_json::Value {
    let (_, _, body) = json_body(app, Some(actor), "GET", &format!("/meditation/{id}"), "").await;
    serde_json::from_slice(&body).unwrap()
}

#[tokio::test]
async fn favoriting_returns_204_and_marks_the_detail_and_library() {
    let app = app();
    let meditation = seed_meditation(&app).await;

    assert_eq!(
        put_favorite(&app, member_actor(), meditation.id()).await,
        StatusCode::NO_CONTENT
    );

    assert_eq!(
        detail(&app, member_actor(), meditation.id()).await["favorite"],
        true
    );
    let (_, _, body) =
        json_body(&app, Some(member_actor()), "GET", "/meditation/library", "").await;
    let library: Vec<serde_json::Value> = serde_json::from_slice(&body).unwrap();
    assert_eq!(library[0]["favorite"], true);
}

#[tokio::test]
async fn an_unfavorited_meditation_reports_favorite_false() {
    let app = app();
    let meditation = seed_meditation(&app).await;

    assert_eq!(
        detail(&app, member_actor(), meditation.id()).await["favorite"],
        false
    );
}

#[tokio::test]
async fn favorite_and_unfavorite_are_idempotent() {
    let app = app();
    let meditation = seed_meditation(&app).await;
    let path = format!("/meditation/{}/favorite", meditation.id());

    assert_eq!(
        put_favorite(&app, member_actor(), meditation.id()).await,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        put_favorite(&app, member_actor(), meditation.id()).await,
        StatusCode::NO_CONTENT
    );
    assert_eq!(list_favorites(&app, member_actor()).await.len(), 1);

    assert_eq!(
        send(&app, Some(member_actor()), "DELETE", &path).await,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        send(&app, Some(member_actor()), "DELETE", &path).await,
        StatusCode::NO_CONTENT
    );
    assert!(list_favorites(&app, member_actor()).await.is_empty());
}

#[tokio::test]
async fn list_holds_each_favorite_meditation_and_marks_it() {
    let app = app();
    let first = seed_meditation(&app).await;
    let a_med = meditation_domain::Meditation::new(
        101,
        "B Meditation",
        meditation_domain::STORED_CONTENT_TYPE,
        1,
        first.storage_key(),
        60_000,
        chrono::Utc::now(),
    )
    .unwrap();
    let b_med = meditation_domain::Meditation::new(
        102,
        "A Meditation",
        meditation_domain::STORED_CONTENT_TYPE,
        1,
        first.storage_key(),
        60_000,
        chrono::Utc::now(),
    )
    .unwrap();
    app.state.seed_meditation(b_med.clone());
    app.state.seed_meditation(a_med.clone());
    put_favorite(&app, member_actor(), b_med.id()).await;
    put_favorite(&app, member_actor(), a_med.id()).await;

    let listed = list_favorites(&app, member_actor()).await;

    // The order itself is the meditation repository's contract (name order);
    // it is asserted where the repository is real and in the application tests.
    let mut names: Vec<&str> = listed
        .iter()
        .map(|row| row["name"].as_str().unwrap())
        .collect();
    names.sort_unstable();
    assert_eq!(names, vec!["A Meditation", "B Meditation"]);
    assert!(listed.iter().all(|row| row["favorite"] == true));
}

#[tokio::test]
async fn another_user_cannot_see_or_inherit_favorites() {
    let app = app();
    let meditation = seed_meditation(&app).await;
    put_favorite(&app, admin_actor(), meditation.id()).await;

    assert!(list_favorites(&app, member_actor()).await.is_empty());
    assert_eq!(
        detail(&app, member_actor(), meditation.id()).await["favorite"],
        false
    );
    assert_eq!(list_favorites(&app, admin_actor()).await.len(), 1);
}

#[tokio::test]
async fn unknown_meditation_is_404_for_both_verbs() {
    let app = app();

    assert_eq!(
        put_favorite(&app, member_actor(), 999).await,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        send(
            &app,
            Some(member_actor()),
            "DELETE",
            "/meditation/999/favorite"
        )
        .await,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn the_favorites_route_is_not_swallowed_by_the_detail_route() {
    let app = app();

    let (status, _, body) = json_body(
        &app,
        Some(member_actor()),
        "GET",
        "/meditation/favorites",
        "",
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&body).unwrap(),
        serde_json::json!([])
    );
}

#[tokio::test]
async fn favorites_require_a_session() {
    let app = app();

    assert_eq!(
        send(&app, None, "GET", "/meditation/favorites").await,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        send(&app, None, "PUT", "/meditation/1/favorite").await,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        send(&app, None, "DELETE", "/meditation/1/favorite").await,
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn mismatched_origin_is_forbidden_for_both_verbs() {
    let app = app();
    let meditation = seed_meditation(&app).await;
    for method in ["PUT", "DELETE"] {
        let (status, _, _) = call(
            &app,
            Some(member_actor()),
            method,
            &format!("/meditation/{}/favorite", meditation.id()),
            vec![("origin", "http://evil.test")],
            axum::body::Body::empty(),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{method}");
    }
    assert!(list_favorites(&app, member_actor()).await.is_empty());
}

#[tokio::test]
async fn missing_origin_is_forbidden_for_both_verbs() {
    use tower::ServiceExt;

    let app = app();
    let meditation = seed_meditation(&app).await;
    for method in ["PUT", "DELETE"] {
        let mut request = axum::http::Request::builder()
            .method(method)
            .uri(format!("/meditation/{}/favorite", meditation.id()))
            .body(axum::body::Body::empty())
            .unwrap();
        request.extensions_mut().insert(member_actor());

        let response = app.router.clone().oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::FORBIDDEN, "{method}");
    }
    assert!(list_favorites(&app, member_actor()).await.is_empty());
}

#[tokio::test]
async fn each_favorite_names_every_program_it_belongs_to() {
    use meditation_application::ports::{MembershipRepository, ProgramRepository};
    use meditation_application::test_support::{FakeMembershipRepository, FakeProgramRepository};

    let app = app();
    let meditation = seed_meditation(&app).await;
    let programs = FakeProgramRepository(app.state.clone());
    let memberships = FakeMembershipRepository(app.state.clone());
    let now = chrono::Utc::now();
    for (offset_seconds, title) in [(0, "Calm Mornings"), (5, "Deep Sleep")] {
        let program = programs.insert(title.to_owned(), None, now).await.unwrap();
        memberships
            .add(
                program.id,
                meditation.id(),
                now + chrono::Duration::seconds(offset_seconds),
            )
            .await
            .unwrap();
    }
    put_favorite(&app, member_actor(), meditation.id()).await;

    let listed = list_favorites(&app, member_actor()).await;

    assert_eq!(
        listed[0]["programs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|program| program["title"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["Calm Mornings", "Deep Sleep"]
    );
}

#[tokio::test]
async fn a_favorite_without_a_program_lists_an_empty_programs_array() {
    let app = app();
    let meditation = seed_meditation(&app).await;
    put_favorite(&app, member_actor(), meditation.id()).await;

    let listed = list_favorites(&app, member_actor()).await;

    assert_eq!(listed[0]["programs"], serde_json::json!([]));
}

async fn put_program_favorite(app: &TestApp, actor: kernel::Actor, id: i64) -> StatusCode {
    send(
        app,
        Some(actor),
        "PUT",
        &format!("/meditation/programs/{id}/favorite"),
    )
    .await
}

async fn list_favorite_programs(app: &TestApp, actor: kernel::Actor) -> Vec<serde_json::Value> {
    let (status, _, body) = json_body(
        app,
        Some(actor),
        "GET",
        "/meditation/programs/favorites",
        "",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    serde_json::from_slice(&body).unwrap()
}

async fn program_detail(app: &TestApp, actor: kernel::Actor, id: i64) -> serde_json::Value {
    let (_, _, body) = json_body(
        app,
        Some(actor),
        "GET",
        &format!("/meditation/programs/{id}"),
        "",
    )
    .await;
    serde_json::from_slice(&body).unwrap()
}

#[tokio::test]
async fn program_favoriting_returns_204_and_marks_detail_and_list() {
    let app = app();
    let program_id = seed_ordered_program(&app).await;

    assert_eq!(
        put_program_favorite(&app, member_actor(), program_id).await,
        StatusCode::NO_CONTENT
    );

    assert_eq!(
        program_detail(&app, member_actor(), program_id).await["favorite"],
        true
    );
    let favorites = list_favorite_programs(&app, member_actor()).await;
    assert_eq!(favorites.len(), 1);
    assert_eq!(favorites[0]["favorite"], true);
}

#[tokio::test]
async fn program_favorite_and_unfavorite_are_idempotent() {
    let app = app();
    let program_id = seed_ordered_program(&app).await;
    let path = format!("/meditation/programs/{program_id}/favorite");

    assert_eq!(
        put_program_favorite(&app, member_actor(), program_id).await,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        put_program_favorite(&app, member_actor(), program_id).await,
        StatusCode::NO_CONTENT
    );
    assert_eq!(list_favorite_programs(&app, member_actor()).await.len(), 1);

    assert_eq!(
        send(&app, Some(member_actor()), "DELETE", &path).await,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        send(&app, Some(member_actor()), "DELETE", &path).await,
        StatusCode::NO_CONTENT
    );
    assert!(list_favorite_programs(&app, member_actor())
        .await
        .is_empty());
}

#[tokio::test]
async fn another_user_cannot_see_or_inherit_program_favorites() {
    let app = app();
    let program_id = seed_ordered_program(&app).await;
    put_program_favorite(&app, admin_actor(), program_id).await;

    assert!(list_favorite_programs(&app, member_actor())
        .await
        .is_empty());
    assert_eq!(
        program_detail(&app, member_actor(), program_id).await["favorite"],
        false
    );
    assert_eq!(list_favorite_programs(&app, admin_actor()).await.len(), 1);
}

#[tokio::test]
async fn unknown_program_is_404_for_both_verbs() {
    let app = app();

    assert_eq!(
        put_program_favorite(&app, member_actor(), 999).await,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        send(
            &app,
            Some(member_actor()),
            "DELETE",
            "/meditation/programs/999/favorite"
        )
        .await,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn the_program_favorites_route_is_not_swallowed_by_the_program_detail_route() {
    let app = app();

    let (status, _, body) = json_body(
        &app,
        Some(member_actor()),
        "GET",
        "/meditation/programs/favorites",
        "",
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&body).unwrap(),
        serde_json::json!([])
    );
}

#[tokio::test]
async fn mismatched_origin_is_forbidden_for_program_favorite_verbs() {
    let app = app();
    let program_id = seed_ordered_program(&app).await;
    for method in ["PUT", "DELETE"] {
        let (status, _, _) = call(
            &app,
            Some(member_actor()),
            method,
            &format!("/meditation/programs/{program_id}/favorite"),
            vec![("origin", "http://evil.test")],
            axum::body::Body::empty(),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{method}");
    }
}

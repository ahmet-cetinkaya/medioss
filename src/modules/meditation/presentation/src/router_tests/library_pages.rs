//! The batch contract of the library, tag and favorite lists (spec 0017
//! FR-001 to FR-005, FR-018, FR-022, FR-023, contracts/list-api.md).
use axum::{body::Body, http::StatusCode};
use kernel::Actor;
use serde_json::{json, Value};

use super::*;

async fn get(app: &TestApp, actor: Actor, path: &str) -> (StatusCode, Value) {
    let (status, _, body) = call(app, Some(actor), "GET", path, vec![], Body::empty()).await;
    (status, serde_json::from_slice(&body).unwrap_or_default())
}

async fn send(app: &TestApp, actor: Actor, method: &str, path: &str, body: Value) -> Value {
    let (status, _, answer) = json_body(app, Some(actor), method, path, &body.to_string()).await;
    assert!(status.is_success(), "{method} {path} {status}");
    serde_json::from_slice(&answer).unwrap_or_default()
}

#[tokio::test]
async fn a_match_in_the_last_batch_is_found_and_counted() {
    let app = app();
    seed_search_library(&app).await;

    let (_, first) = get(&app, member_actor(), "/meditation/library").await;
    let (_, found) = get(&app, member_actor(), "/meditation/library?q=walk&limit=5").await;

    assert_eq!(first["total"], 120);
    assert_eq!(first["items"].as_array().unwrap().len(), 50);
    // "Forest Walk" sorts after the first batch.
    assert_eq!(found["total"], 20);
    assert_eq!(library_q(&app, "?q=walk&limit=5").await.len(), 20);
}

#[tokio::test]
async fn the_library_can_leave_out_members_of_a_program() {
    let app = app();
    seed_search_library(&app).await;

    let (_, unassigned) = get(&app, admin_actor(), "/meditation/library?unassigned=true").await;
    let (_, addable) = get(&app, admin_actor(), "/meditation/library?not_in_program=1").await;

    // Meditation 3 is in program 1 and meditation 5 in program 2.
    assert_eq!(unassigned["total"], 118);
    assert_eq!(addable["total"], 119);
    let held = |listed: Vec<Value>| listed.iter().any(|entry| entry["id"] == 3);
    assert!(!held(library_q(&app, "?unassigned=true").await));
    assert!(!held(library_q(&app, "?not_in_program=1").await));
    assert_eq!(
        get(
            &app,
            admin_actor(),
            "/meditation/library?unassigned=true&not_in_program=1"
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
}

#[tokio::test]
async fn every_tag_arrives_over_the_batches() {
    let app = app();
    for n in 0..120 {
        let name = json!({ "name": format!("tag {n:03}") });
        send(&app, admin_actor(), "POST", "/meditation/tags", name).await;
    }

    let listed = whole_list(&app, admin_actor(), "/meditation/tags").await;

    let names: std::collections::HashSet<&str> = listed
        .iter()
        .filter_map(|tag| tag["name"].as_str())
        .collect();
    assert_eq!((listed.len(), names.len()), (120, 120));
}

#[tokio::test]
async fn another_member_sees_no_favorite_in_any_batch() {
    let app = app();
    seed_search_library(&app).await;
    for id in [1, 2, 3] {
        let path = format!("/meditation/{id}/favorite");
        send(&app, member_actor(), "PUT", &path, Value::Null).await;
    }

    let own = whole_list(&app, member_actor(), "/meditation/favorites?limit=2").await;
    let others = whole_list(&app, admin_actor(), "/meditation/favorites?limit=2").await;

    assert_eq!(own.len(), 3);
    assert!(others.is_empty());
}

#[tokio::test]
async fn a_bad_size_or_continuation_is_refused_on_every_list() {
    let app = app();

    for path in [
        "/meditation/library",
        "/meditation/library/tags",
        "/meditation/tags",
        "/meditation/favorites",
        "/meditation/programs/favorites",
    ] {
        for size in ["0", "101"] {
            let uri = format!("{path}?limit={size}");
            let (status, _) = get(&app, admin_actor(), &uri).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}");
        }
        for damaged in ["zz", "41", "41.41.41"] {
            let headers = vec![("list-cursor", damaged)];
            let actor = Some(admin_actor());
            let (status, _, _) = call(&app, actor, "GET", path, headers, Body::empty()).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{path} {damaged}");
        }
    }
}

#[tokio::test]
async fn a_program_member_row_carries_its_tags() {
    let app = app();
    seed_search_library(&app).await;
    let name = json!({ "name": "Sleep" });
    let sleep = send(&app, admin_actor(), "POST", "/meditation/tags", name).await;
    let tags = json!({ "tag_ids": [sleep["id"]] });
    // Program 1 holds meditation 3.
    send(
        &app,
        admin_actor(),
        "PUT",
        "/meditation/meditations/3/tags",
        tags,
    )
    .await;

    let (_, members) = get(&app, member_actor(), "/meditation/programs/1/members").await;

    assert_eq!(members["items"][0]["id"], 3);
    assert_eq!(members["items"][0]["tags"][0]["name"], "Sleep");
}

#[tokio::test]
async fn the_continuation_of_another_member_shows_nothing_of_theirs() {
    let app = app();
    seed_search_library(&app).await;
    for path in [
        "/meditation/1/favorite",
        "/meditation/2/favorite",
        "/meditation/3/favorite",
        "/meditation/programs/1/favorite",
        "/meditation/programs/2/favorite",
    ] {
        send(&app, member_actor(), "PUT", path, Value::Null).await;
    }

    for list in ["/meditation/favorites", "/meditation/programs/favorites"] {
        let (_, own) = get(&app, member_actor(), &format!("{list}?limit=1")).await;
        let next = own["next"].as_str().expect("more favorites follow");
        let headers = vec![("list-cursor", next)];
        let actor = Some(admin_actor());
        let (status, _, body) = call(&app, actor, "GET", list, headers, Body::empty()).await;

        assert_eq!(status, StatusCode::OK, "{list}");
        let answer: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(answer["items"], json!([]), "{list}");
    }
}

//! Spec 0017, US6: members and notes in batches, the main action, the continue
//! card's name, one-place moves and the bounded recent list.
use axum::{body::Body, http::StatusCode};
use kernel::Actor;
use serde_json::{json, Value};

use super::helpers::*;

async fn get(app: &TestApp, actor: Actor, uri: &str) -> (StatusCode, Value) {
    let (status, _, body) = call(app, Some(actor), "GET", uri, vec![], Body::empty()).await;
    (status, serde_json::from_slice(&body).unwrap_or_default())
}

async fn move_one(app: &TestApp, program: i64, meditation: i64, body: &str) -> (StatusCode, Value) {
    let (status, _, answer) = json_body(
        app,
        Some(admin_actor()),
        "POST",
        &format!("/meditation/programs/{program}/members/{meditation}/move"),
        body,
    )
    .await;
    (status, serde_json::from_slice(&answer).unwrap_or_default())
}

async fn complete(app: &TestApp, meditation: i64) {
    let (status, _, _) = json_body(
        app,
        Some(member_actor()),
        "PUT",
        &format!("/meditation/{meditation}/completed"),
        r#"{"completed":true}"#,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn every_batch_of_members_counts_all_of_them() {
    let app = app();
    let program = seed_ordered_program(&app).await;
    let uri = format!("/meditation/programs/{program}/members?limit=2");

    let (_, first) = get(&app, member_actor(), &uri).await;
    let next = first["next"].as_str().expect("more").to_owned();
    let (status, _, body) = call(
        &app,
        Some(member_actor()),
        "GET",
        &uri,
        vec![("list-cursor", &next)],
        Body::empty(),
    )
    .await;
    let second: Value = serde_json::from_slice(&body).unwrap();

    assert_eq!(status, StatusCode::OK);
    assert_eq!(first["total"], 3);
    assert_eq!(second["total"], 3);
    assert_eq!(second["next"], Value::Null);
    assert_eq!(
        member_ids(&app, program).await,
        vec![1, 2, 3],
        "both batches together"
    );
    assert_eq!(second["items"][0]["id"], 3);
}

#[tokio::test]
async fn a_bad_size_or_continuation_is_refused() {
    let app = app();
    let program = seed_ordered_program(&app).await;
    for uri in [
        format!("/meditation/programs/{program}/members?limit=0"),
        format!("/meditation/programs/{program}/members?limit=101"),
        "/meditation/1/notes?limit=0".to_owned(),
        "/meditation/recent-programs?limit=0".to_owned(),
        "/meditation/recent-programs?limit=101".to_owned(),
    ] {
        let (status, _) = get(&app, member_actor(), &uri).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}");
    }
    for uri in [
        format!("/meditation/programs/{program}/members"),
        "/meditation/1/notes".to_owned(),
    ] {
        let (status, _, _) = call(
            &app,
            Some(member_actor()),
            "GET",
            &uri,
            vec![("list-cursor", "41")],
            Body::empty(),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}");
    }
}

#[tokio::test]
async fn notes_come_newest_first_in_batches_of_the_caller() {
    let app = app();
    seed_ordered_program(&app).await;
    for (actor, text) in [
        (member_actor(), "one"),
        (admin_actor(), "another author"),
        (member_actor(), "two"),
        (member_actor(), "three"),
    ] {
        let (status, _, _) = json_body(
            &app,
            Some(actor),
            "POST",
            "/meditation/1/notes",
            &json!({ "text": text }).to_string(),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
    }

    let (_, first) = get(&app, member_actor(), "/meditation/1/notes?limit=2").await;
    let notes = whole_list(&app, member_actor(), "/meditation/1/notes?limit=2").await;

    assert_eq!(first["items"].as_array().unwrap().len(), 2);
    let texts: Vec<&str> = notes.iter().filter_map(|n| n["text"].as_str()).collect();
    assert_eq!(texts, ["three", "two", "one"]);
}

#[tokio::test]
async fn the_program_names_its_main_action() {
    let app = app();
    let program = seed_ordered_program(&app).await;
    let uri = format!("/meditation/programs/{program}");

    let (_, fresh) = get(&app, member_actor(), &uri).await;
    complete(&app, 1).await;
    let (_, partly) = get(&app, member_actor(), &uri).await;
    complete(&app, 2).await;
    complete(&app, 3).await;
    let (_, done) = get(&app, member_actor(), &uri).await;

    assert_eq!(
        fresh["primary_action"],
        json!({"kind": "start", "meditation_id": 1})
    );
    assert_eq!(fresh["title"], "P");
    assert_eq!(
        partly["primary_action"],
        json!({"kind": "continue", "meditation_id": 2})
    );
    assert_eq!(
        done["primary_action"],
        json!({"kind": "play_again", "meditation_id": 1})
    );
    assert_eq!(done["progress"], 1.0);
}

#[tokio::test]
async fn the_continue_card_gets_the_meditations_name() {
    let app = app();
    seed_ordered_program(&app).await;
    let (status, _, _) = json_body(
        &app,
        Some(member_actor()),
        "POST",
        "/meditation/2/playback-state",
        r#"{"position_ms":500}"#,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, body) = get(&app, member_actor(), "/meditation/continue").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["meditation_id"], 2);
    assert_eq!(body["meditation_name"], "M1");
}

#[tokio::test]
async fn a_move_exchanges_one_place_and_a_refusal_changes_nothing() {
    let app = app();
    let program = seed_ordered_program(&app).await;

    let (status, _) = move_one(&app, program, 3, r#"{"direction":"up","neighbor_id":2}"#).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(member_ids(&app, program).await, vec![1, 3, 2]);

    let (status, body) =
        move_one(&app, program, 1, r#"{"direction":"down","neighbor_id":2}"#).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"], "the meditation beside it has changed");

    let (status, body) =
        move_one(&app, program, 9, r#"{"direction":"up","neighbor_id":null}"#).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"], "the meditation is no longer in the program");
    assert_eq!(member_ids(&app, program).await, vec![1, 3, 2]);

    let (status, _) = move_one(&app, 999, 1, r#"{"direction":"up","neighbor_id":null}"#).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

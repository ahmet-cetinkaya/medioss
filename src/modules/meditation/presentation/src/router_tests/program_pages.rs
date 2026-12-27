//! The batch contract of the program and category lists (spec 0017 FR-001 to
//! FR-005, contracts/list-api.md).
use axum::{body::Body, http::StatusCode};
use kernel::Actor;
use meditation_application::ports::{CategoryRepository, MembershipRepository, ProgramRepository};
use meditation_application::test_support::{
    FakeCategoryRepository, FakeMembershipRepository, FakeProgramRepository,
};
use serde_json::Value;

use super::*;

async fn get(app: &TestApp, path: &str, continuation: Option<&str>) -> (StatusCode, Value) {
    get_as(app, member_actor(), path, continuation).await
}

async fn get_as(
    app: &TestApp,
    actor: Actor,
    path: &str,
    continuation: Option<&str>,
) -> (StatusCode, Value) {
    let headers = continuation
        .map(|text| vec![("list-cursor", text)])
        .unwrap_or_default();
    let (status, _, body) = call(app, Some(actor), "GET", path, headers, Body::empty()).await;
    (status, serde_json::from_slice(&body).unwrap_or_default())
}

/// Follows `path` to its end, `limit` at a time, and returns every title.
async fn follow(app: &TestApp, path: &str) -> Vec<String> {
    let mut titles = Vec::new();
    let mut next: Option<String> = None;
    loop {
        let (status, batch) = get(app, path, next.as_deref()).await;
        assert_eq!(status, StatusCode::OK, "{path}");
        for item in batch["items"].as_array().expect("items") {
            let title = item["title"].as_str().or_else(|| item["name"].as_str());
            titles.push(title.expect("a title or a name").to_owned());
        }
        match batch["next"].as_str() {
            Some(text) => next = Some(text.to_owned()),
            None => return titles,
        }
    }
}

async fn seed_programs(app: &TestApp, titles: &[&str]) -> Vec<i64> {
    let programs = FakeProgramRepository(app.state.clone());
    let mut ids = Vec::new();
    for title in titles {
        let program = programs.insert((*title).to_owned(), None, chrono::Utc::now());
        ids.push(program.await.unwrap().id);
    }
    ids
}

async fn seed_category(app: &TestApp, name: &str, program_ids: &[i64]) -> i64 {
    let category = FakeCategoryRepository(app.state.clone())
        .insert(name.to_owned(), chrono::Utc::now())
        .await
        .unwrap();
    let programs = FakeProgramRepository(app.state.clone());
    for id in program_ids {
        programs.set_category(*id, Some(category.id)).await.unwrap();
    }
    category.id
}

#[tokio::test]
async fn a_request_without_a_size_returns_one_batch_of_fifty() {
    let app = app();
    let titles: Vec<String> = (0..51).map(|n| format!("Program {n:02}")).collect();
    seed_programs(&app, &titles.iter().map(String::as_str).collect::<Vec<_>>()).await;

    let (_, first) = get(&app, "/meditation/programs", None).await;

    assert_eq!(first["items"].as_array().unwrap().len(), 50);
    assert!(first["next"].is_string());
    assert_eq!(follow(&app, "/meditation/programs").await, titles);
}

#[tokio::test]
async fn equal_titles_are_followed_to_the_end_without_loss_or_repeat() {
    let app = app();
    let ids = seed_programs(&app, &["Calm", "Calm", "Alba", "Calm"]).await;
    seed_category(&app, "Focus", &ids[..2]).await;

    for path in [
        "/meditation/programs?limit=1",
        "/meditation/programs?limit=1&order=category",
    ] {
        assert_eq!(follow(&app, path).await.len(), ids.len(), "{path}");
    }
}

#[tokio::test]
async fn a_size_outside_the_range_is_refused_on_every_list() {
    let app = app();

    for path in [
        "/meditation/programs?limit=0",
        "/meditation/programs?limit=101",
        "/meditation/categories?limit=0",
        "/meditation/categories?limit=101",
        "/meditation/programs/groups?limit=101",
        "/meditation/programs/groups?row_limit=0",
    ] {
        assert_eq!(
            get(&app, path, None).await.0,
            StatusCode::BAD_REQUEST,
            "{path}"
        );
    }
}

#[tokio::test]
async fn an_unreadable_continuation_is_refused_on_every_list() {
    let app = app();
    seed_programs(&app, &["Calm"]).await;

    for path in [
        "/meditation/programs",
        "/meditation/categories",
        "/meditation/programs/groups",
    ] {
        for damaged in ["zz", "41", "41.41.41.41.41"] {
            assert_eq!(
                get(&app, path, Some(damaged)).await.0,
                StatusCode::BAD_REQUEST,
                "{path} {damaged}"
            );
        }
    }
}

#[tokio::test]
async fn an_unknown_filter_value_is_refused() {
    let app = app();

    for path in [
        "/meditation/programs?state=done",
        "/meditation/programs?category=focus",
        "/meditation/programs?order=newest",
        "/meditation/programs/groups?state=done",
    ] {
        assert_eq!(
            get(&app, path, None).await.0,
            StatusCode::BAD_REQUEST,
            "{path}"
        );
    }
}

#[tokio::test]
async fn filters_cover_the_whole_list_and_hold_for_later_batches() {
    let app = app();
    let ids = seed_programs(&app, &["Aim", "Base", "Zen"]).await;
    let memberships = FakeMembershipRepository(app.state.clone());
    memberships
        .add(ids[0], 900, chrono::Utc::now())
        .await
        .unwrap();
    memberships
        .add(ids[2], 901, chrono::Utc::now())
        .await
        .unwrap();

    assert_eq!(
        follow(&app, "/meditation/programs?limit=1&not_containing=900").await,
        ["Base", "Zen"]
    );
    assert_eq!(
        follow(&app, "/meditation/programs?limit=1&q=a").await,
        ["Aim", "Base"]
    );
    assert_eq!(
        follow(&app, "/meditation/programs?limit=1&state=not-started").await,
        ["Aim", "Base", "Zen"]
    );
}

#[tokio::test]
async fn category_order_and_groups_put_uncategorized_programs_last() {
    let app = app();
    let ids = seed_programs(&app, &["Loose", "Night", "Aim"]).await;
    let sleep = seed_category(&app, "Sleep", &ids[1..2]).await;
    seed_category(&app, "Focus", &ids[2..3]).await;

    assert_eq!(
        follow(&app, "/meditation/programs?limit=1&order=category").await,
        ["Aim", "Night", "Loose"]
    );
    assert_eq!(
        follow(&app, &format!("/meditation/programs?category={sleep}")).await,
        ["Night"]
    );
    assert_eq!(
        follow(&app, "/meditation/programs?category=none").await,
        ["Loose"]
    );

    let (_, first) = get(
        &app,
        "/meditation/programs/groups?limit=2&row_limit=1",
        None,
    )
    .await;
    let next = first["next"].as_str().expect("a third row follows");
    let (_, second) = get(&app, "/meditation/programs/groups?limit=2", Some(next)).await;
    assert_eq!(first["items"][0]["category"]["name"], "Focus");
    assert_eq!(first["items"][1]["category"]["name"], "Sleep");
    assert_eq!(second["items"][0]["category"], Value::Null);
    assert_eq!(second["items"][0]["programs"]["items"][0]["title"], "Loose");
    assert_eq!(second["next"], Value::Null);
}

#[tokio::test]
async fn categories_come_in_batches_with_counts() {
    let app = app();
    let ids = seed_programs(&app, &["Loose", "Night", "Aim"]).await;
    seed_category(&app, "Sleep", &ids[1..2]).await;
    seed_category(&app, "Focus", &ids[2..3]).await;

    let (_, first) = get(&app, "/meditation/categories?limit=1", None).await;

    assert_eq!(first["items"][0]["name"], "Focus");
    assert_eq!(first["items"][0]["program_count"], 1);
    assert_eq!(first["uncategorized_count"], 1);
    assert_eq!(
        follow(&app, "/meditation/categories?limit=1").await,
        ["Focus", "Sleep"]
    );
}

#[tokio::test]
async fn changes_between_batches_neither_repeat_nor_lose_a_program() {
    let app = app();
    let titles: Vec<String> = (0..60).map(|n| format!("Program {n:02}")).collect();
    let ids = seed_programs(&app, &titles.iter().map(String::as_str).collect::<Vec<_>>()).await;
    let (_, first) = get(&app, "/meditation/programs?limit=25", None).await;

    // Another person removes 20 programs, seen and unseen ones, and adds 20
    // that sort before and after the position reached.
    let programs = FakeProgramRepository(app.state.clone());
    for id in &ids[15..35] {
        programs.delete(*id).await.unwrap();
    }
    let added: Vec<String> = (0..10)
        .flat_map(|n| [format!("Program 05 {n}"), format!("Program 50 {n}")])
        .collect();
    seed_programs(&app, &added.iter().map(String::as_str).collect::<Vec<_>>()).await;

    let mut seen: Vec<String> = titles_of(&first);
    let mut next = first["next"].as_str().map(str::to_owned);
    while let Some(continuation) = next {
        let (_, batch) = get(&app, "/meditation/programs?limit=25", Some(&continuation)).await;
        seen.extend(titles_of(&batch));
        next = batch["next"].as_str().map(str::to_owned);
    }

    let unique: std::collections::HashSet<&String> = seen.iter().collect();
    assert_eq!(unique.len(), seen.len(), "a program was returned twice");
    let stayed = titles[..15].iter().chain(&titles[35..]);
    for title in stayed {
        assert!(seen.contains(title), "{title} is missing");
    }
}

fn titles_of(batch: &Value) -> Vec<String> {
    batch["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|item| item["title"].as_str().expect("a title").to_owned())
        .collect()
}

use crate::ports::QueryHandler;
use std::sync::Arc;

use chrono::Utc;

use crate::ports::TagRepository;
use crate::ports::{
    CategoryRepository, MeditationRepository, MembershipRepository, ProgramRepository,
};
use crate::queries::list_library::DurationBand;
use crate::queries::list_library::{ListLibraryQuery, ListLibraryQueryHandler};
use crate::test_support::{
    FakeCategoryRepository, FakeMeditationRepository, FakeMembershipRepository,
    FakeProgramRepository, FakeTagRepository, RepoState,
};

type SeededLibrary = (
    Arc<FakeMeditationRepository>,
    Arc<FakeMembershipRepository>,
    Arc<FakeProgramRepository>,
    Arc<FakeCategoryRepository>,
    Arc<FakeTagRepository>,
);

async fn seeded_list_library() -> SeededLibrary {
    let meditations = Arc::new(FakeMeditationRepository(RepoState::new()));
    let memberships = Arc::new(FakeMembershipRepository(RepoState::new()));
    let programs = Arc::new(FakeProgramRepository(RepoState::new()));
    let categories = Arc::new(FakeCategoryRepository(RepoState::new()));
    let now = Utc::now();

    for i in 0..120 {
        let name = match i % 6 {
            0 => "Morning Breathing",
            1 => "Café Quietude",
            2 => "Evening Calm",
            3 => "Dreamscape",
            4 => "Breathing Exercise",
            _ => "Forest Walk",
        };
        meditations
            .insert(
                name.to_owned(),
                "audio/ogg",
                1000,
                format!("k/{name}/{i}"),
                1000,
                now,
                None,
            )
            .await
            .unwrap();
    }
    let focus_program = programs
        .insert("Focus Program".to_owned(), None, now)
        .await
        .unwrap()
        .id;
    let sleep = categories.insert("Sleep".to_owned(), now).await.unwrap();
    let home_program = programs
        .insert("Home Collection".to_owned(), None, now)
        .await
        .unwrap()
        .id;
    programs
        .set_category(home_program, Some(sleep.id))
        .await
        .unwrap();
    memberships.add(focus_program, 3, now).await.unwrap();
    memberships.add(home_program, 5, now).await.unwrap();
    let tags = Arc::new(FakeTagRepository(RepoState::new()));
    (meditations, memberships, programs, categories, tags)
}

async fn search_library(seeded: &SeededLibrary, query: Option<&str>) -> Vec<i64> {
    filter_library(seeded, query, None, &[]).await
}

async fn filter_library(
    seeded: &SeededLibrary,
    query: Option<&str>,
    duration: Option<DurationBand>,
    tag_ids: &[i64],
) -> Vec<i64> {
    let mut ids: Vec<i64> = ListLibraryQueryHandler::new(
        seeded.0.clone(),
        seeded.1.clone(),
        seeded.2.clone(),
        seeded.3.clone(),
        seeded.4.clone(),
    )
    .handle(ListLibraryQuery {
        query: query.map(str::to_owned),
        duration,
        tag_ids: tag_ids.to_vec(),
    })
    .await
    .unwrap()
    .iter()
    .map(|entry| entry.meditation.id())
    .collect();
    ids.sort_unstable();
    ids
}

#[tokio::test]
async fn blank_query_returns_the_full_library() {
    let seeded = seeded_list_library().await;
    for query in [None, Some(""), Some("   ")] {
        let ids = search_library(&seeded, query).await;
        assert_eq!(ids.len(), 120, "query: {query:?}");
    }
}

#[tokio::test]
async fn name_matches_case_and_diacritic_insensitively() {
    let seeded = seeded_list_library().await;
    for query in ["morning", "MORNING", "breath"] {
        let ids = search_library(&seeded, Some(query)).await;
        let expected = if query == "breath" { 40 } else { 20 };
        assert_eq!(ids.len(), expected, "query: {query}");
    }
    let ids = search_library(&seeded, Some("cafe quietude")).await;
    assert_eq!(ids.len(), 20);
}

#[tokio::test]
async fn program_and_category_names_match() {
    let seeded = seeded_list_library().await;
    let ids = search_library(&seeded, Some("focus")).await;
    assert_eq!(ids, vec![3]);
    let ids = search_library(&seeded, Some("sleep")).await;
    assert_eq!(ids, vec![5]);
}

#[tokio::test]
async fn multi_term_requires_every_term() {
    let seeded = seeded_list_library().await;
    let ids = search_library(&seeded, Some("morning breathing")).await;
    assert_eq!(ids.len(), 20);
    let ids = search_library(&seeded, Some("morning dreamscape")).await;
    assert!(ids.is_empty());
}

#[tokio::test]
async fn no_match_returns_an_empty_list() {
    let seeded = seeded_list_library().await;
    let ids = search_library(&seeded, Some("xyzzy")).await;
    assert!(ids.is_empty());
}

const MINUTE_MS: i64 = 60_000;

/// 30 meditations: 1-5 are 5, 10, 15, 20 and 25 minutes, 6 has an unknown
/// length, the rest are 1 minute. Tag "Sleep" is on ids 1-3 and 7, "Focus" on 2 and 7.
async fn seeded_lengths_and_tags() -> (SeededLibrary, i64, i64) {
    let meditations = Arc::new(FakeMeditationRepository(RepoState::new()));
    let now = Utc::now();
    let minutes = [5, 10, 15, 20, 25, 0];
    for i in 0..30usize {
        let ms = minutes.get(i).map_or(MINUTE_MS, |m| m * MINUTE_MS);
        meditations
            .insert(
                format!("M{i}"),
                "audio/ogg",
                1000,
                format!("k/{i}"),
                ms,
                now,
                None,
            )
            .await
            .unwrap();
    }
    let tags = Arc::new(FakeTagRepository(RepoState::new()));
    let sleep = tags
        .insert("Sleep".into(), "sleep".into())
        .await
        .unwrap()
        .id;
    let focus = tags
        .insert("Focus".into(), "focus".into())
        .await
        .unwrap()
        .id;
    for id in [1, 2, 3, 7] {
        tags.set_for_meditation(id, &[sleep]).await.unwrap();
    }
    tags.set_for_meditation(2, &[sleep, focus]).await.unwrap();
    tags.set_for_meditation(7, &[sleep, focus]).await.unwrap();
    let seeded = (
        meditations,
        Arc::new(FakeMembershipRepository(RepoState::new())),
        Arc::new(FakeProgramRepository(RepoState::new())),
        Arc::new(FakeCategoryRepository(RepoState::new())),
        tags,
    );
    (seeded, sleep, focus)
}

#[tokio::test]
async fn each_duration_band_lists_exactly_its_meditations() {
    let (seeded, _, _) = seeded_lengths_and_tags().await;
    let under = filter_library(&seeded, None, Some(DurationBand::Under10), &[]).await;
    assert_eq!(under.len(), 1 + 24, "5 minutes plus the 24 one-minute ones");
    assert!(under.contains(&1) && !under.contains(&6));
    let middle = filter_library(&seeded, None, Some(DurationBand::TenToTwenty), &[]).await;
    assert_eq!(middle, vec![2, 3, 4]);
    let over = filter_library(&seeded, None, Some(DurationBand::Over20), &[]).await;
    assert_eq!(over, vec![5]);
}

#[tokio::test]
async fn several_tags_require_every_tag_and_combine_with_a_band_and_search() {
    let (seeded, sleep, focus) = seeded_lengths_and_tags().await;
    assert_eq!(
        filter_library(&seeded, None, None, &[sleep]).await,
        vec![1, 2, 3, 7]
    );
    assert_eq!(
        filter_library(&seeded, None, None, &[sleep, focus]).await,
        vec![2, 7]
    );
    assert_eq!(
        filter_library(&seeded, None, Some(DurationBand::TenToTwenty), &[sleep]).await,
        vec![2, 3]
    );
    assert_eq!(
        filter_library(&seeded, Some("M2"), None, &[sleep]).await,
        vec![3]
    );
}

#[tokio::test]
async fn an_unknown_tag_is_ignored_and_no_filter_lists_everything() {
    let (seeded, sleep, _) = seeded_lengths_and_tags().await;
    assert_eq!(filter_library(&seeded, None, None, &[777]).await.len(), 30);
    assert_eq!(
        filter_library(&seeded, None, None, &[777, sleep])
            .await
            .len(),
        4
    );
    assert_eq!(filter_library(&seeded, None, None, &[]).await.len(), 30);
}

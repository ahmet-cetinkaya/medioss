use std::sync::Arc;

use kernel::{PageLimit, UserId};

use crate::ports::ProgramRepository;
use crate::ports::{
    CategoryRepository, MembershipRepository, PlaybackStateRepository, QueryHandler,
};
use crate::queries::list_programs::{
    CategoryFilter, ListProgramsQuery, ListProgramsQueryHandler, ProgramOrder, ProgramState,
};
use crate::test_support::TestDeps;

const USER: i64 = 1;

fn handler(deps: &TestDeps) -> ListProgramsQueryHandler {
    ListProgramsQueryHandler::new(
        deps.programs.clone(),
        deps.categories.clone(),
        deps.memberships.clone(),
        deps.playback.clone(),
    )
}

fn query() -> ListProgramsQuery {
    ListProgramsQuery::first_batch(UserId::new(USER))
}

/// Follows the list to its end and returns the titles of each batch.
async fn batches(deps: &TestDeps, mut query: ListProgramsQuery, size: usize) -> Vec<Vec<String>> {
    query.limit = PageLimit::new(size).unwrap();
    let handler = handler(deps);
    let mut batches = Vec::new();
    loop {
        let page = handler.handle(query.clone()).await.expect("list");
        batches.push(
            page.items
                .into_iter()
                .map(|listed| listed.program.title)
                .collect(),
        );
        let Some(next) = page.next else {
            return batches;
        };
        query.after = Some(next);
    }
}

async fn category(deps: &Arc<TestDeps>, name: &str) -> i64 {
    deps.categories
        .insert(name.to_owned(), deps.clock.0)
        .await
        .unwrap()
        .id
}

async fn program_in(deps: &TestDeps, title: &str, category_id: Option<i64>) -> i64 {
    let id = deps.seed_program(title).await;
    deps.programs.set_category(id, category_id).await.unwrap();
    id
}

async fn member(deps: &TestDeps, program_id: i64, meditation_id: i64, completed: bool) {
    deps.memberships
        .add(program_id, meditation_id, deps.clock.0)
        .await
        .unwrap();
    deps.playback
        .set_completed(UserId::new(USER), meditation_id, completed)
        .await
        .unwrap();
}

#[tokio::test]
async fn every_program_is_returned_once_in_title_order() {
    let deps = TestDeps::new();
    for title in ["Dawn", "Calm", "Ember", "Calm", "Alba"] {
        deps.seed_program(title).await;
    }

    assert_eq!(
        batches(&deps, query(), 2).await,
        [vec!["Alba", "Calm"], vec!["Calm", "Dawn"], vec!["Ember"]]
    );
}

#[tokio::test]
async fn a_batch_continues_after_a_deleted_last_item() {
    let deps = TestDeps::new();
    deps.seed_program("Alba").await;
    let last_shown = deps.seed_program("Calm").await;
    deps.seed_program("Dawn").await;
    let mut first = query();
    first.limit = PageLimit::new(2).unwrap();
    let page = handler(&deps).handle(first.clone()).await.unwrap();
    deps.programs.delete(last_shown).await.unwrap();

    first.after = page.next;
    let rest = handler(&deps).handle(first).await.unwrap();

    assert_eq!(rest.items.len(), 1);
    assert_eq!(rest.items[0].program.title, "Dawn");
    assert_eq!(rest.next, None);
}

#[tokio::test]
async fn category_order_puts_uncategorized_last_across_batches() {
    let deps = Arc::new(TestDeps::new());
    let sleep = category(&deps, "Sleep").await;
    let focus = category(&deps, "Focus").await;
    program_in(&deps, "Alba", None).await;
    program_in(&deps, "Zen", None).await;
    program_in(&deps, "Night", Some(sleep)).await;
    program_in(&deps, "Deep", Some(focus)).await;
    program_in(&deps, "Aim", Some(focus)).await;
    let mut grouped = query();
    grouped.order = ProgramOrder::Category;

    for size in 1..=5 {
        let all: Vec<String> = batches(&deps, grouped.clone(), size).await.concat();
        assert_eq!(all, ["Aim", "Deep", "Night", "Alba", "Zen"], "size {size}");
    }
}

#[tokio::test]
async fn category_order_goes_on_when_the_last_shown_category_is_deleted() {
    let deps = Arc::new(TestDeps::new());
    let focus = category(&deps, "Focus").await;
    let sleep = category(&deps, "Sleep").await;
    program_in(&deps, "Aim", Some(focus)).await;
    program_in(&deps, "Night", Some(sleep)).await;
    let mut grouped = query();
    grouped.order = ProgramOrder::Category;
    grouped.limit = PageLimit::new(1).unwrap();
    let page = handler(&deps).handle(grouped.clone()).await.unwrap();
    deps.categories.delete(focus).await.unwrap();
    deps.programs.clear_category(focus).await.unwrap();

    grouped.after = page.next;
    grouped.limit = PageLimit::default();
    let rest = handler(&deps).handle(grouped).await.unwrap();

    let titles: Vec<&str> = rest
        .items
        .iter()
        .map(|item| item.program.title.as_str())
        .collect();
    assert_eq!(titles, ["Night", "Aim"]);
}

#[tokio::test]
async fn a_state_filter_finds_the_program_that_sorts_last() {
    let deps = TestDeps::new();
    let started = deps.seed_program("Alba").await;
    deps.seed_program("Calm").await;
    let finished = deps.seed_program("Zen").await;
    member(&deps, started, 101, true).await;
    member(&deps, started, 102, false).await;
    member(&deps, finished, 103, true).await;

    for (state, expected, progress) in [
        (ProgramState::Completed, "Zen", 1.0),
        (ProgramState::InProgress, "Alba", 0.5),
        (ProgramState::NotStarted, "Calm", 0.0),
    ] {
        let mut wanted = query();
        wanted.state = Some(state);
        wanted.limit = PageLimit::new(1).unwrap();
        let page = handler(&deps).handle(wanted).await.unwrap();
        assert_eq!(page.items[0].program.title, expected);
        assert_eq!(page.items[0].progress, progress);
        assert_eq!(page.next, None);
    }
}

#[tokio::test]
async fn filters_narrow_by_category_title_and_membership() {
    let deps = Arc::new(TestDeps::new());
    let focus = category(&deps, "Focus").await;
    let aim = program_in(&deps, "Aim", Some(focus)).await;
    program_in(&deps, "Deep Aim", Some(focus)).await;
    program_in(&deps, "Alba", None).await;
    member(&deps, aim, 104, false).await;

    let titles = |query: ListProgramsQuery| {
        let deps = deps.clone();
        async move { batches(&deps, query, 50).await.concat() }
    };
    let mut in_category = query();
    in_category.category = Some(CategoryFilter::Category(focus));
    let mut uncategorized = query();
    uncategorized.category = Some(CategoryFilter::Uncategorized);
    let mut searched = query();
    searched.search = Some("AIM".to_owned());
    let mut without = query();
    without.not_containing = Some(104);

    assert_eq!(titles(in_category).await, ["Aim", "Deep Aim"]);
    assert_eq!(titles(uncategorized).await, ["Alba"]);
    assert_eq!(titles(searched).await, ["Aim", "Deep Aim"]);
    assert_eq!(titles(without).await, ["Alba", "Deep Aim"]);
}

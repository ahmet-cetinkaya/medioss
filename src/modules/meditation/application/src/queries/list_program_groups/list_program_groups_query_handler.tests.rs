use kernel::{PageLimit, UserId};

use crate::ports::{
    CategoryRepository, MembershipRepository, PlaybackStateRepository, ProgramRepository,
    QueryHandler,
};
use crate::queries::list_program_groups::{
    ListProgramGroupsQuery, ListProgramGroupsQueryHandler, ProgramGroup,
};
use crate::queries::list_programs::{
    CategoryFilter, ListProgramsQuery, ListProgramsQueryHandler, ProgramState,
};
use crate::test_support::TestDeps;

fn handler(deps: &TestDeps) -> ListProgramGroupsQueryHandler {
    ListProgramGroupsQueryHandler::new(
        deps.programs.clone(),
        deps.categories.clone(),
        deps.memberships.clone(),
        deps.playback.clone(),
    )
}

fn query(rows: usize, row_programs: usize) -> ListProgramGroupsQuery {
    ListProgramGroupsQuery {
        user_id: UserId::new(1),
        limit: PageLimit::new(rows).unwrap(),
        row_limit: PageLimit::new(row_programs).unwrap(),
        after: None,
        state: None,
    }
}

async fn program_in(deps: &TestDeps, title: &str, category: &str) -> (i64, i64) {
    let category_id = match deps.categories.find_by_name(category).await.unwrap() {
        Some(found) => found.id,
        None => {
            deps.categories
                .insert(category.to_owned(), deps.clock.0)
                .await
                .unwrap()
                .id
        }
    };
    let id = deps.seed_program(title).await;
    deps.programs
        .set_category(id, Some(category_id))
        .await
        .unwrap();
    (id, category_id)
}

fn name_of(group: &ProgramGroup) -> &str {
    group
        .category
        .as_ref()
        .map_or("-", |category| category.name.as_str())
}

#[tokio::test]
async fn rows_come_in_category_order_with_the_uncategorized_one_last() {
    let deps = TestDeps::new();
    deps.seed_program("Loose").await;
    program_in(&deps, "Night", "Sleep").await;
    program_in(&deps, "Aim", "Focus").await;
    deps.categories
        .insert("Empty".into(), deps.clock.0)
        .await
        .unwrap();

    let first = handler(&deps).handle(query(2, 12)).await.unwrap();
    let mut rest = query(2, 12);
    rest.after = first.next.clone();
    let second = handler(&deps).handle(rest).await.unwrap();

    let names: Vec<&str> = first.items.iter().map(name_of).collect();
    assert_eq!(names, ["Focus", "Sleep"]);
    let names: Vec<&str> = second.items.iter().map(name_of).collect();
    assert_eq!(names, ["-"]);
    assert_eq!(second.next, None);
}

#[tokio::test]
async fn a_row_continues_through_the_category_list() {
    let deps = TestDeps::new();
    let (_, category_id) = program_in(&deps, "Aim", "Focus").await;
    program_in(&deps, "Deep", "Focus").await;
    program_in(&deps, "Zone", "Focus").await;

    let page = handler(&deps).handle(query(6, 2)).await.unwrap();
    let row = &page.items[0].programs;
    let mut next = ListProgramsQuery::first_batch(UserId::new(1));
    next.category = Some(CategoryFilter::Category(category_id));
    next.after = row.next.clone();
    let following = ListProgramsQueryHandler::new(
        deps.programs.clone(),
        deps.categories.clone(),
        deps.memberships.clone(),
        deps.playback.clone(),
    )
    .handle(next)
    .await
    .unwrap();

    assert_eq!(row.items.len(), 2);
    assert_eq!(following.items.len(), 1);
    assert_eq!(following.items[0].program.title, "Zone");
    assert_eq!(following.next, None);
}

#[tokio::test]
async fn a_state_leaves_out_rows_without_a_match() {
    let deps = TestDeps::new();
    program_in(&deps, "Aim", "Focus").await;
    let (finished, _) = program_in(&deps, "Night", "Sleep").await;
    deps.memberships
        .add(finished, 7, deps.clock.0)
        .await
        .unwrap();
    deps.playback
        .set_completed(UserId::new(1), 7, true)
        .await
        .unwrap();

    let mut completed = query(6, 12);
    completed.state = Some(ProgramState::Completed);
    let page = handler(&deps).handle(completed).await.unwrap();

    let names: Vec<&str> = page.items.iter().map(name_of).collect();
    assert_eq!(names, ["Sleep"]);
    assert_eq!(page.next, None);
}

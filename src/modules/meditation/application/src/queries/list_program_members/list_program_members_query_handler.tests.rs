use kernel::PageLimit;

use crate::ports::{QueryHandler, TagRepository};
use crate::queries::list_program_members::{
    ListProgramMembersQuery, ListProgramMembersQueryHandler,
};
use crate::test_support::TestDeps;
use crate::ApplicationError;

fn service(deps: &TestDeps) -> ListProgramMembersQueryHandler {
    ListProgramMembersQueryHandler::new(
        deps.programs.clone(),
        deps.memberships.clone(),
        deps.tags.clone(),
    )
}

#[tokio::test]
async fn lists_members_in_position_order() {
    let deps = TestDeps::new();
    let program = deps.seed_program("Program").await;
    let first = deps.seed_meditation_in(program, "First").await.id();
    let second = deps.seed_meditation_in(program, "Second").await.id();

    let members = service(&deps)
        .handle(ListProgramMembersQuery {
            program_id: program,
            after: None,
            limit: PageLimit::default(),
        })
        .await
        .expect("members");

    let ids: Vec<i64> = members
        .page
        .items
        .iter()
        .map(|member| member.membership.meditation_id)
        .collect();
    assert_eq!(ids, vec![first, second]);
}

#[tokio::test]
async fn known_empty_program_lists_nothing() {
    let deps = TestDeps::new();
    let program = deps.seed_program("Empty").await;

    let members = service(&deps)
        .handle(ListProgramMembersQuery {
            program_id: program,
            after: None,
            limit: PageLimit::default(),
        })
        .await
        .expect("members");

    assert!(members.page.items.is_empty());
    assert_eq!(members.total, 0);
}

#[tokio::test]
async fn unknown_program_is_not_found_rather_than_empty() {
    let deps = TestDeps::new();

    let result = service(&deps)
        .handle(ListProgramMembersQuery {
            program_id: 9999,
            after: None,
            limit: PageLimit::default(),
        })
        .await;

    assert_eq!(result, Err(ApplicationError::NotFound));
}

#[tokio::test]
async fn each_member_carries_its_own_tags() {
    let deps = TestDeps::new();
    let program = deps.seed_program("Program").await;
    let tagged = deps.seed_meditation_in(program, "Tagged").await.id();
    deps.seed_meditation_in(program, "Plain").await;
    let sleep = deps
        .tags
        .insert("Sleep".to_owned(), "sleep".to_owned())
        .await
        .unwrap();
    deps.tags
        .set_for_meditation(tagged, &[sleep.id])
        .await
        .unwrap();

    let members = service(&deps)
        .handle(ListProgramMembersQuery {
            program_id: program,
            after: None,
            limit: PageLimit::default(),
        })
        .await
        .expect("members");

    let tags: Vec<Vec<&str>> = members
        .page
        .items
        .iter()
        .map(|member| member.tags.iter().map(|tag| tag.name.as_str()).collect())
        .collect();
    assert_eq!(tags, [vec!["Sleep"], Vec::new()]);
}

use kernel::PageLimit;

use crate::ports::{CategoryRepository, ProgramRepository, QueryHandler};
use crate::queries::list_categories::{
    CategoryList, ListCategoriesQuery, ListCategoriesQueryHandler,
};
use crate::test_support::TestDeps;

async fn list(deps: &TestDeps, query: ListCategoriesQuery) -> CategoryList {
    ListCategoriesQueryHandler::new(deps.categories.clone(), deps.programs.clone())
        .handle(query)
        .await
        .expect("list")
}

fn names_and_counts(listed: &CategoryList) -> Vec<(&str, usize)> {
    listed
        .page
        .items
        .iter()
        .map(|item| (item.category.name.as_str(), item.program_count))
        .collect()
}

#[tokio::test]
async fn empty_when_no_categories() {
    let listed = list(&TestDeps::new(), ListCategoriesQuery::default()).await;

    assert!(listed.page.items.is_empty());
    assert_eq!(listed.page.next, None);
    assert_eq!(listed.uncategorized_count, 0);
}

#[tokio::test]
async fn categories_come_in_batches_with_their_program_counts() {
    let deps = TestDeps::new();
    let sleep = deps
        .categories
        .insert("Sleep".into(), deps.clock.0)
        .await
        .unwrap();
    deps.categories
        .insert("Focus".into(), deps.clock.0)
        .await
        .unwrap();
    for title in ["Night", "Dusk"] {
        let id = deps.seed_program(title).await;
        deps.programs
            .set_category(id, Some(sleep.id))
            .await
            .unwrap();
    }
    deps.seed_program("Loose").await;
    let mut query = ListCategoriesQuery {
        limit: PageLimit::new(1).unwrap(),
        after: None,
    };

    let first = list(&deps, query.clone()).await;
    query.after = first.page.next.clone();
    let second = list(&deps, query).await;

    assert_eq!(names_and_counts(&first), [("Focus", 0)]);
    assert_eq!(names_and_counts(&second), [("Sleep", 2)]);
    assert_eq!(second.page.next, None);
    assert_eq!(second.uncategorized_count, 1);
}

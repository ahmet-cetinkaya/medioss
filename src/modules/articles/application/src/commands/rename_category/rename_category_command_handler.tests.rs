use super::*;
use crate::test_support::FakeRepositories;
use std::sync::Arc;

fn repo_with_category() -> FakeRepositories {
    FakeRepositories::with_state(crate::test_support::RepositoryState {
        categories: vec![articles_domain::ArticleCategory::new(1, "Uyku").unwrap()],
        next_category_id: 1,
        ..Default::default()
    })
}

#[tokio::test]
async fn renames_category() {
    let repo = repo_with_category();
    let handler = RenameCategoryCommandHandler::new(Arc::new(repo.clone()));
    let renamed = handler
        .handle(RenameCategoryCommand {
            id: 1,
            name: "Uyku Rehberi".into(),
        })
        .await
        .unwrap();
    assert_eq!(renamed.name, "Uyku Rehberi");
}

#[tokio::test]
async fn renaming_onto_existing_name_is_duplicate() {
    let repo = FakeRepositories::with_state(crate::test_support::RepositoryState {
        categories: vec![
            articles_domain::ArticleCategory::new(1, "Uyku").unwrap(),
            articles_domain::ArticleCategory::new(2, "Nefes").unwrap(),
        ],
        next_category_id: 2,
        ..Default::default()
    });
    let handler = RenameCategoryCommandHandler::new(Arc::new(repo.clone()));
    assert_eq!(
        handler
            .handle(RenameCategoryCommand {
                id: 1,
                name: "nefes".into()
            })
            .await,
        Err(ApplicationError::DuplicateCategory)
    );
}

#[tokio::test]
async fn missing_category_is_not_found() {
    let repo = repo_with_category();
    let handler = RenameCategoryCommandHandler::new(Arc::new(repo.clone()));
    assert_eq!(
        handler
            .handle(RenameCategoryCommand {
                id: 99,
                name: "Yeni".into()
            })
            .await,
        Err(ApplicationError::NotFound)
    );
}

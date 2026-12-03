use super::*;
use crate::test_support::FakeRepositories;

#[tokio::test]
async fn creates_category() {
    let categories = FakeRepositories::default();
    let handler = CreateCategoryCommandHandler::new(Arc::new(categories.clone()));
    let category = handler
        .handle(CreateCategoryCommand {
            name: "Rehberler".into(),
        })
        .await
        .unwrap();
    assert_eq!(category.name, "Rehberler");
}

#[tokio::test]
async fn duplicate_name_is_rejected_case_insensitively() {
    let categories = FakeRepositories::with_state(crate::test_support::RepositoryState {
        categories: vec![articles_domain::ArticleCategory::new(1, "Uyku").unwrap()],
        ..Default::default()
    });
    let handler = CreateCategoryCommandHandler::new(Arc::new(categories.clone()));
    assert_eq!(
        handler
            .handle(CreateCategoryCommand {
                name: "UYKU".into()
            })
            .await,
        Err(ApplicationError::DuplicateCategory)
    );
}

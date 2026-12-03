use super::*;
use articles_application::queries::list_categories::CategoryWithCount;
use articles_domain::ArticleCategory;

#[test]
fn category_dto_carries_the_name_and_article_count() {
    let dto = CategoryDto::from(CategoryWithCount {
        category: ArticleCategory::new(3, "Sleep").unwrap(),
        article_count: 4,
    });
    assert_eq!(
        (dto.id, dto.name.as_str(), dto.article_count),
        (3, "Sleep", 4)
    );
}

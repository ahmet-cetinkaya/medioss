use std::sync::Arc;

use super::list_categories_query::ListCategoriesQuery;
use super::list_categories_query_validator::ListCategoriesQueryValidator;
use crate::ports::{CategoryRepository, QueryHandler};
use crate::ApplicationError;
use articles_domain::ArticleCategory;

/// A category with its current article count, for the category list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryWithCount {
    pub category: ArticleCategory,
    pub article_count: i64,
}

pub struct ListCategoriesQueryHandler {
    categories: Arc<dyn CategoryRepository>,
    validator: ListCategoriesQueryValidator,
}

impl ListCategoriesQueryHandler {
    pub fn new(categories: Arc<dyn CategoryRepository>) -> Self {
        Self {
            categories,
            validator: Default::default(),
        }
    }
}

#[async_trait::async_trait]
impl QueryHandler<ListCategoriesQuery> for ListCategoriesQueryHandler {
    type Output = Vec<CategoryWithCount>;

    async fn handle(&self, query: ListCategoriesQuery) -> Result<Self::Output, ApplicationError> {
        self.validator.validate(&query)?;
        let categories = self
            .categories
            .list()
            .await
            .map_err(ApplicationError::Repository)?;
        let mut result = Vec::with_capacity(categories.len());
        for category in categories {
            let article_count = self
                .categories
                .article_count(category.id)
                .await
                .map_err(ApplicationError::Repository)?;
            result.push(CategoryWithCount {
                category,
                article_count,
            });
        }
        Ok(result)
    }
}

#[cfg(test)]
#[path = "list_categories_query_handler.tests.rs"]
mod tests;

use std::sync::Arc;

use super::list_articles_query::ListArticlesQuery;
use super::list_articles_query_validator::ListArticlesQueryValidator;
use crate::ports::{ArticleRepository, QueryHandler};
use crate::ApplicationError;
use articles_domain::Article;

pub struct ListArticlesQueryHandler {
    articles: Arc<dyn ArticleRepository>,
    validator: ListArticlesQueryValidator,
}

impl ListArticlesQueryHandler {
    pub fn new(articles: Arc<dyn ArticleRepository>) -> Self {
        Self {
            articles,
            validator: Default::default(),
        }
    }
}

#[async_trait::async_trait]
impl QueryHandler<ListArticlesQuery> for ListArticlesQueryHandler {
    type Output = Vec<Article>;

    async fn handle(&self, query: ListArticlesQuery) -> Result<Self::Output, ApplicationError> {
        self.validator.validate(&query)?;
        let search = query
            .search
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        self.articles
            .list(query.category_id, search)
            .await
            .map_err(ApplicationError::Repository)
    }
}

#[cfg(test)]
#[path = "list_articles_query_handler.tests.rs"]
mod tests;

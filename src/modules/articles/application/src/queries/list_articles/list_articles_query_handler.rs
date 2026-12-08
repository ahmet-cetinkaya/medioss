use std::sync::Arc;

use super::list_articles_query::ListArticlesQuery;
use super::list_articles_query_validator::ListArticlesQueryValidator;
use crate::ports::{ArticleFavoriteRepository, ArticleRepository, QueryHandler};
use crate::ApplicationError;
use articles_domain::Article;

pub struct ListArticlesQueryHandler {
    articles: Arc<dyn ArticleRepository>,
    favorites: Arc<dyn ArticleFavoriteRepository>,
    validator: ListArticlesQueryValidator,
}

impl ListArticlesQueryHandler {
    pub fn new(
        articles: Arc<dyn ArticleRepository>,
        favorites: Arc<dyn ArticleFavoriteRepository>,
    ) -> Self {
        Self {
            articles,
            favorites,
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
        let mut articles = self
            .articles
            .list(query.category_id, search)
            .await
            .map_err(ApplicationError::Repository)?;
        if let Some(user_id) = query.favorites_of {
            let favorite_ids = self
                .favorites
                .ids_for_user(user_id)
                .await
                .map_err(ApplicationError::Repository)?;
            articles.retain(|article| favorite_ids.contains(&article.id));
        }
        Ok(articles)
    }
}

#[cfg(test)]
#[path = "list_articles_query_handler.tests.rs"]
mod tests;

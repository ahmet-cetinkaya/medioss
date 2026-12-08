use std::sync::Arc;

use super::get_daily_article_query::GetDailyArticleQuery;
use super::get_daily_article_query_validator::GetDailyArticleQueryValidator;
use crate::ports::{ArticleRepository, QueryHandler};
use crate::ApplicationError;
use articles_domain::Article;
use chrono::Datelike;

pub struct GetDailyArticleQueryHandler {
    articles: Arc<dyn ArticleRepository>,
    validator: GetDailyArticleQueryValidator,
}

impl GetDailyArticleQueryHandler {
    pub fn new(articles: Arc<dyn ArticleRepository>) -> Self {
        Self {
            articles,
            validator: Default::default(),
        }
    }
}

#[async_trait::async_trait]
impl QueryHandler<GetDailyArticleQuery> for GetDailyArticleQueryHandler {
    type Output = Option<Article>;

    async fn handle(&self, query: GetDailyArticleQuery) -> Result<Self::Output, ApplicationError> {
        self.validator.validate(&query)?;
        let mut articles = self
            .articles
            .list(None, None)
            .await
            .map_err(ApplicationError::Repository)?;
        // Ordered by id, not by the list's newest-first order, so an article
        // saved later today does not move the day's pick.
        articles.sort_by_key(|article| article.id);
        let Some(index) = kernel::daily_index(query.today.num_days_from_ce(), articles.len())
        else {
            return Ok(None);
        };
        Ok(articles.into_iter().nth(index))
    }
}

#[cfg(test)]
#[path = "get_daily_article_query_handler.tests.rs"]
mod tests;

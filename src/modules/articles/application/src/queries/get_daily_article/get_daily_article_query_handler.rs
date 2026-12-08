use std::sync::Arc;

use super::get_daily_article_query::GetDailyArticleQuery;
use super::get_daily_article_query_validator::GetDailyArticleQueryValidator;
use crate::ports::{ArticleRepository, Clock, QueryHandler};
use crate::ApplicationError;
use articles_domain::Article;
use chrono::Datelike;

pub struct GetDailyArticleQueryHandler {
    articles: Arc<dyn ArticleRepository>,
    clock: Arc<dyn Clock>,
    validator: GetDailyArticleQueryValidator,
}

impl GetDailyArticleQueryHandler {
    pub fn new(articles: Arc<dyn ArticleRepository>, clock: Arc<dyn Clock>) -> Self {
        Self {
            articles,
            clock,
            validator: Default::default(),
        }
    }
}

#[async_trait::async_trait]
impl QueryHandler<GetDailyArticleQuery> for GetDailyArticleQueryHandler {
    type Output = Option<Article>;

    async fn handle(&self, query: GetDailyArticleQuery) -> Result<Self::Output, ApplicationError> {
        self.validator.validate(&query)?;
        let count = self
            .articles
            .count()
            .await
            .map_err(ApplicationError::Repository)?;
        let day = self.clock.now().await.num_days_from_ce();
        // Ordered by id, not by the list's newest-first order, so an article
        // saved later today does not move the day's pick.
        let Some(index) = usize::try_from(count)
            .ok()
            .and_then(|count| kernel::daily_index(day, count))
        else {
            return Ok(None);
        };
        self.articles
            .nth_by_id(index as u64)
            .await
            .map_err(ApplicationError::Repository)
    }
}

#[cfg(test)]
#[path = "get_daily_article_query_handler.tests.rs"]
mod tests;

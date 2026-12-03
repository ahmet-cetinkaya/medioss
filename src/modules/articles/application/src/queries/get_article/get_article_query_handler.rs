use std::sync::Arc;

use super::get_article_query::GetArticleQuery;
use super::get_article_query_validator::GetArticleQueryValidator;
use crate::ports::{ArticleRepository, MediaRepository, QueryHandler};
use crate::ApplicationError;
use articles_domain::{embedded_media_ids, Article, ArticleMedia};

pub struct GetArticleQueryHandler {
    articles: Arc<dyn ArticleRepository>,
    media: Arc<dyn MediaRepository>,
    validator: GetArticleQueryValidator,
}

impl GetArticleQueryHandler {
    pub fn new(articles: Arc<dyn ArticleRepository>, media: Arc<dyn MediaRepository>) -> Self {
        Self {
            articles,
            media,
            validator: Default::default(),
        }
    }
}

/// The article detail the reading view renders.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleDetail {
    pub article: Article,
    /// Media of this article plus the cover, ordered by id.
    pub media: Vec<ArticleMedia>,
    /// Body `media://` ids with no row behind them (e.g. media deleted by a
    /// concurrent edit); the UI renders a placeholder for these.
    pub broken_media_ids: Vec<i64>,
}

#[async_trait::async_trait]
impl QueryHandler<GetArticleQuery> for GetArticleQueryHandler {
    type Output = ArticleDetail;

    async fn handle(&self, query: GetArticleQuery) -> Result<Self::Output, ApplicationError> {
        self.validator.validate(&query)?;
        let article = self
            .articles
            .find(query.id)
            .await
            .map_err(ApplicationError::Repository)?
            .ok_or(ApplicationError::NotFound)?;
        let mut media = self
            .media
            .list_for_article(query.id)
            .await
            .map_err(ApplicationError::Repository)?;
        if let Some(cover_id) = article.cover_media_id {
            if let Ok(Some(cover)) = self.media.find(cover_id).await {
                if !media.iter().any(|m| m.id == cover_id) {
                    media.push(cover);
                }
            }
        }
        media.sort_by_key(|m| m.id);
        let broken = embedded_media_ids(&article.body)
            .into_iter()
            .filter(|id| !media.iter().any(|m| m.id == *id))
            .collect();
        Ok(ArticleDetail {
            article,
            media,
            broken_media_ids: broken,
        })
    }
}

#[cfg(test)]
#[path = "get_article_query_handler.tests.rs"]
mod tests;

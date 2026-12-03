use std::sync::Arc;

use super::create_article_command::CreateArticleCommand;
use super::create_article_command_validator::{
    referenced_media_ids, CreateArticleCommandValidator,
};
use crate::ports::{
    ArticleRecord, ArticleRepository, CategoryRepository, ClaimObjection, CommandHandler,
    MediaRepository,
};
use crate::ApplicationError;
use articles_domain::Article;

pub struct CreateArticleCommandHandler {
    articles: Arc<dyn ArticleRepository>,
    categories: Arc<dyn CategoryRepository>,
    media: Arc<dyn MediaRepository>,
    validator: CreateArticleCommandValidator,
}

impl CreateArticleCommandHandler {
    pub fn new(
        articles: Arc<dyn ArticleRepository>,
        categories: Arc<dyn CategoryRepository>,
        media: Arc<dyn MediaRepository>,
    ) -> Self {
        Self {
            articles,
            categories,
            media,
            validator: Default::default(),
        }
    }
}

/// Shared claim step of create and update: performs the article-scoped
/// claim/cleanup, mapping a foreign or unknown reference to an error.
async fn ensure_claimable(
    media: &Arc<dyn MediaRepository>,
    article_id: i64,
    referenced: &[i64],
) -> Result<(), ApplicationError> {
    let outcome = media
        .claim_and_cleanup(article_id, referenced, referenced)
        .await
        .map_err(ApplicationError::Repository)?;
    match outcome {
        Ok(_) => Ok(()),
        Err(objections) => objections_to_error(objections),
    }
}

fn objections_to_error(objections: Vec<(i64, ClaimObjection)>) -> Result<(), ApplicationError> {
    match objections.first() {
        None => Ok(()),
        Some((_, ClaimObjection::ClaimedByOtherArticle)) => {
            Err(ApplicationError::MediaClaimedByOther)
        }
        Some((_, ClaimObjection::UnknownMedia)) => {
            Err(ApplicationError::InvalidInput("media reference"))
        }
    }
}

#[async_trait::async_trait]
impl CommandHandler<CreateArticleCommand> for CreateArticleCommandHandler {
    type Output = Article;

    async fn handle(
        &self,
        command: CreateArticleCommand,
    ) -> Result<Self::Output, ApplicationError> {
        self.validator.validate(&command)?;
        if self
            .categories
            .find(command.category_id)
            .await
            .map_err(ApplicationError::Repository)?
            .is_none()
        {
            return Err(ApplicationError::NotFound);
        }
        let now = chrono::Utc::now();
        let article = self
            .articles
            .create(ArticleRecord {
                title: command.title.clone(),
                category_id: command.category_id,
                cover_media_id: command.cover_media_id,
                body: command.body.clone(),
                now,
            })
            .await
            .map_err(ApplicationError::Repository)?;
        let referenced = referenced_media_ids(&command);
        if let Err(error) = ensure_claimable(&self.media, article.id, &referenced).await {
            // The article was saved but its media claim failed; remove the
            // article again so a bad reference never leaves a half-wired save.
            let _ = self.articles.delete(article.id).await;
            return Err(error);
        }
        Ok(article)
    }
}

#[cfg(test)]
#[path = "create_article_command_handler.tests.rs"]
mod tests;

use std::sync::Arc;

use super::update_article_command::UpdateArticleCommand;
use super::update_article_command_validator::{
    referenced_media_ids, UpdateArticleCommandValidator,
};
use crate::ports::{
    ArticleRecord, ArticleRepository, BlobStore, CategoryRepository, ClaimObjection,
    CommandHandler, MediaRepository,
};
use crate::ApplicationError;
use articles_domain::Article;

pub struct UpdateArticleCommandHandler {
    articles: Arc<dyn ArticleRepository>,
    categories: Arc<dyn CategoryRepository>,
    media: Arc<dyn MediaRepository>,
    blobs: Arc<dyn BlobStore>,
    validator: UpdateArticleCommandValidator,
}

impl UpdateArticleCommandHandler {
    pub fn new(
        articles: Arc<dyn ArticleRepository>,
        categories: Arc<dyn CategoryRepository>,
        media: Arc<dyn MediaRepository>,
        blobs: Arc<dyn BlobStore>,
    ) -> Self {
        Self {
            articles,
            categories,
            media,
            blobs,
            validator: Default::default(),
        }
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
impl CommandHandler<UpdateArticleCommand> for UpdateArticleCommandHandler {
    type Output = Article;

    async fn handle(
        &self,
        command: UpdateArticleCommand,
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
        if self
            .articles
            .find(command.id)
            .await
            .map_err(ApplicationError::Repository)?
            .is_none()
        {
            return Err(ApplicationError::NotFound);
        }
        let referenced = referenced_media_ids(&command);
        // Claim/cleanup first: on objection nothing about the article changed.
        let outcome = self
            .media
            .claim_and_cleanup(command.id, &referenced, &referenced)
            .await
            .map_err(ApplicationError::Repository)?;
        let removed_keys = match outcome {
            Ok(claim) => claim.deleted_keys,
            Err(objections) => {
                objections_to_error(objections)?;
                Vec::new()
            }
        };
        let updated = self
            .articles
            .update(
                command.id,
                ArticleRecord {
                    title: command.title,
                    category_id: command.category_id,
                    cover_media_id: command.cover_media_id,
                    body: command.body,
                    now: chrono::Utc::now(),
                },
            )
            .await
            .map_err(ApplicationError::Repository)?
            .ok_or(ApplicationError::NotFound)?;
        // The rows are already gone; a file that cannot be removed now is
        // unreachable and harmless, so it must not fail the saved article.
        for key in removed_keys {
            let _ = self.blobs.delete(&key).await;
        }
        Ok(updated)
    }
}

#[cfg(test)]
#[path = "update_article_command_handler.tests.rs"]
mod tests;

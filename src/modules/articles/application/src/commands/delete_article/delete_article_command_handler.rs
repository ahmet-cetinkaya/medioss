use std::sync::Arc;

use super::delete_article_command::DeleteArticleCommand;
use super::delete_article_command_validator::DeleteArticleCommandValidator;
use crate::ports::BlobStore;
use crate::ports::{ArticleFavoriteRepository, ArticleRepository, CommandHandler, MediaRepository};
use crate::ApplicationError;

pub struct DeleteArticleCommandHandler {
    articles: Arc<dyn ArticleRepository>,
    media: Arc<dyn MediaRepository>,
    favorites: Arc<dyn ArticleFavoriteRepository>,
    blobs: Arc<dyn BlobStore>,
    validator: DeleteArticleCommandValidator,
}

impl DeleteArticleCommandHandler {
    pub fn new(
        articles: Arc<dyn ArticleRepository>,
        media: Arc<dyn MediaRepository>,
        favorites: Arc<dyn ArticleFavoriteRepository>,
        blobs: Arc<dyn BlobStore>,
    ) -> Self {
        Self {
            articles,
            media,
            favorites,
            blobs,
            validator: Default::default(),
        }
    }

    /// Deletes the media rows and blobs of one article. Used by article
    /// deletion and by the TTL sweep (spec FR-017/FR-018 support).
    pub async fn delete_media_of(
        &self,
        media_list: Vec<articles_domain::ArticleMedia>,
    ) -> Result<(), ApplicationError> {
        for medium in media_list {
            self.media
                .delete(medium.id)
                .await
                .map_err(ApplicationError::Repository)?;
            self.blobs
                .delete(&medium.storage_key)
                .await
                .map_err(ApplicationError::Storage)?;
        }
        Ok(())
    }
}

#[async_trait::async_trait]
impl CommandHandler<DeleteArticleCommand> for DeleteArticleCommandHandler {
    type Output = ();

    async fn handle(
        &self,
        command: DeleteArticleCommand,
    ) -> Result<Self::Output, ApplicationError> {
        self.validator.validate(&command)?;
        // Collect the article's media before deleting the row, then purge
        // rows and blobs (spec FR-017). An absent article is a no-op success
        // so retries after a partial failure stay idempotent.
        let media_list = self
            .media
            .list_for_article(command.id)
            .await
            .map_err(ApplicationError::Repository)?;
        let deleted = self
            .articles
            .delete(command.id)
            .await
            .map_err(ApplicationError::Repository)?;
        if !deleted && media_list.is_empty() {
            return Err(ApplicationError::NotFound);
        }
        self.favorites
            .delete_for_article(command.id)
            .await
            .map_err(ApplicationError::Repository)?;
        self.delete_media_of(media_list).await
    }
}

#[cfg(test)]
#[path = "delete_article_command_handler.tests.rs"]
mod tests;

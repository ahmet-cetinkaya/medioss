use std::sync::Arc;

use super::update_article_command::UpdateArticleCommand;
use super::update_article_command_validator::{
    referenced_media_ids, UpdateArticleCommandValidator,
};
use crate::commands::ensure_cover_image::ensure_cover_image;
use crate::ports::{
    ArticleRecord, ArticleRepository, ArticleSave, BlobStore, CategoryRepository, ClaimObjection,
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

fn objections_to_error(
    objections: Vec<(i64, ClaimObjection)>,
) -> Result<Article, ApplicationError> {
    match objections.first() {
        None => Err(ApplicationError::InvalidInput("media reference")),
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
        ensure_cover_image(self.media.as_ref(), command.cover_media_id).await?;
        let referenced = referenced_media_ids(&command);
        let record = ArticleRecord {
            title: command.title,
            description: command.description,
            category_id: command.category_id,
            cover_media_id: command.cover_media_id,
            body: command.body,
            now: chrono::Utc::now(),
        };
        let (article, removed_keys) = match self
            .articles
            .save(Some(command.id), record, &referenced)
            .await
            .map_err(ApplicationError::Repository)?
        {
            ArticleSave::Saved {
                article,
                removed_keys,
            } => (article, removed_keys),
            ArticleSave::MediaRejected(objections) => return objections_to_error(objections),
            ArticleSave::NotFound => return Err(ApplicationError::NotFound),
        };
        // The rows are already gone; a file that cannot be removed now is
        // unreachable and harmless, so it must not fail the saved article.
        for key in removed_keys {
            let _ = self.blobs.delete(&key).await;
        }
        Ok(article)
    }
}

#[cfg(test)]
#[path = "update_article_command_handler.tests.rs"]
mod tests;

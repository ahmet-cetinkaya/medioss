use std::sync::Arc;

use super::create_article_command::CreateArticleCommand;
use super::create_article_command_validator::{
    referenced_media_ids, CreateArticleCommandValidator,
};
use crate::commands::ensure_cover_image::ensure_cover_image;
use crate::ports::{
    ArticleRecord, ArticleRepository, ArticleSave, CategoryRepository, ClaimObjection,
    CommandHandler, MediaRepository,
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
        match self
            .articles
            .save(None, record, &referenced)
            .await
            .map_err(ApplicationError::Repository)?
        {
            ArticleSave::Saved { article, .. } => Ok(article),
            ArticleSave::MediaRejected(objections) => objections_to_error(objections),
            ArticleSave::NotFound => Err(ApplicationError::NotFound),
        }
    }
}

#[cfg(test)]
#[path = "create_article_command_handler.tests.rs"]
mod tests;

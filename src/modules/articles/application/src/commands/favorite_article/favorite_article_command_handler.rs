use std::sync::Arc;

use super::favorite_article_command::FavoriteArticleCommand;
use super::favorite_article_command_validator::FavoriteArticleCommandValidator;
use crate::ports::CommandHandler;
use crate::ports::{ArticleFavoriteRepository, ArticleRepository, Clock};
use crate::ApplicationError;

pub struct FavoriteArticleCommandHandler {
    validator: FavoriteArticleCommandValidator,
    articles: Arc<dyn ArticleRepository>,
    favorites: Arc<dyn ArticleFavoriteRepository>,
    clock: Arc<dyn Clock>,
}

impl FavoriteArticleCommandHandler {
    pub fn new(
        articles: Arc<dyn ArticleRepository>,
        favorites: Arc<dyn ArticleFavoriteRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            validator: FavoriteArticleCommandValidator,
            articles,
            favorites,
            clock,
        }
    }
}

#[async_trait::async_trait]
impl CommandHandler<FavoriteArticleCommand> for FavoriteArticleCommandHandler {
    type Output = ();

    async fn handle(&self, command: FavoriteArticleCommand) -> Result<(), ApplicationError> {
        self.validator.validate(&command)?;
        let found = self
            .articles
            .find(command.article_id)
            .await
            .map_err(ApplicationError::Repository)?;
        if found.is_none() {
            return Err(ApplicationError::NotFound);
        }
        let now = self.clock.now().await;
        self.favorites
            .add(command.user_id, command.article_id, now)
            .await
            .map_err(ApplicationError::Repository)
    }
}

#[cfg(test)]
#[path = "favorite_article_command_handler.tests.rs"]
mod tests;

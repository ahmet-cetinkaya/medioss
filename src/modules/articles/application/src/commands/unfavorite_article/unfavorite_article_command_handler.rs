use std::sync::Arc;

use super::unfavorite_article_command::UnfavoriteArticleCommand;
use super::unfavorite_article_command_validator::UnfavoriteArticleCommandValidator;
use crate::ports::CommandHandler;
use crate::ports::{ArticleFavoriteRepository, ArticleRepository};
use crate::ApplicationError;

pub struct UnfavoriteArticleCommandHandler {
    validator: UnfavoriteArticleCommandValidator,
    articles: Arc<dyn ArticleRepository>,
    favorites: Arc<dyn ArticleFavoriteRepository>,
}

impl UnfavoriteArticleCommandHandler {
    pub fn new(
        articles: Arc<dyn ArticleRepository>,
        favorites: Arc<dyn ArticleFavoriteRepository>,
    ) -> Self {
        Self {
            validator: UnfavoriteArticleCommandValidator,
            articles,
            favorites,
        }
    }
}

#[async_trait::async_trait]
impl CommandHandler<UnfavoriteArticleCommand> for UnfavoriteArticleCommandHandler {
    type Output = ();

    async fn handle(&self, command: UnfavoriteArticleCommand) -> Result<(), ApplicationError> {
        self.validator.validate(&command)?;
        let found = self
            .articles
            .find(command.article_id)
            .await
            .map_err(ApplicationError::Repository)?;
        if found.is_none() {
            return Err(ApplicationError::NotFound);
        }
        self.favorites
            .remove(command.user_id, command.article_id)
            .await
            .map(|_| ())
            .map_err(ApplicationError::Repository)
    }
}

#[cfg(test)]
#[path = "unfavorite_article_command_handler.tests.rs"]
mod tests;

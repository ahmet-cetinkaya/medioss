use std::sync::Arc;

use super::rename_category_command::RenameCategoryCommand;
use super::rename_category_command_validator::RenameCategoryCommandValidator;
use crate::ports::{CategoryRepository, CommandHandler};
use crate::ApplicationError;
use articles_domain::ArticleCategory;

pub struct RenameCategoryCommandHandler {
    categories: Arc<dyn CategoryRepository>,
    validator: RenameCategoryCommandValidator,
}

impl RenameCategoryCommandHandler {
    pub fn new(categories: Arc<dyn CategoryRepository>) -> Self {
        Self {
            categories,
            validator: Default::default(),
        }
    }
}

#[async_trait::async_trait]
impl CommandHandler<RenameCategoryCommand> for RenameCategoryCommandHandler {
    type Output = ArticleCategory;

    async fn handle(
        &self,
        command: RenameCategoryCommand,
    ) -> Result<Self::Output, ApplicationError> {
        self.validator.validate(&command)?;
        match self
            .categories
            .rename(command.id, &command.name)
            .await
            .map_err(|error| {
                if error == DUPLICATE_NAME_MARKER {
                    ApplicationError::DuplicateCategory
                } else {
                    ApplicationError::Repository(error)
                }
            })? {
            Some(category) => Ok(category),
            None => Err(ApplicationError::NotFound),
        }
    }
}

/// The one error string `CategoryRepository::rename` uses to report a
/// duplicate name; a typed channel replaces it at the infrastructure seam.
pub const DUPLICATE_NAME_MARKER: &str = "duplicate category name";

#[cfg(test)]
#[path = "rename_category_command_handler.tests.rs"]
mod tests;

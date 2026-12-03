use std::sync::Arc;

use super::create_category_command::CreateCategoryCommand;
use super::create_category_command_validator::CreateCategoryCommandValidator;
use crate::ports::{CategoryRepository, CommandHandler};
use crate::ApplicationError;
use articles_domain::ArticleCategory;

pub struct CreateCategoryCommandHandler {
    categories: Arc<dyn CategoryRepository>,
    validator: CreateCategoryCommandValidator,
}

impl CreateCategoryCommandHandler {
    pub fn new(categories: Arc<dyn CategoryRepository>) -> Self {
        Self {
            categories,
            validator: Default::default(),
        }
    }
}

#[async_trait::async_trait]
impl CommandHandler<CreateCategoryCommand> for CreateCategoryCommandHandler {
    type Output = ArticleCategory;

    async fn handle(
        &self,
        command: CreateCategoryCommand,
    ) -> Result<Self::Output, ApplicationError> {
        self.validator.validate(&command)?;
        // The repository checks name_taken and inserts in one transaction;
        // this pre-check only fails fast for the common UI case.
        if self
            .categories
            .name_taken(&command.name)
            .await
            .map_err(ApplicationError::Repository)?
        {
            return Err(ApplicationError::DuplicateCategory);
        }
        self.categories
            .create(&command.name)
            .await
            .map_err(ApplicationError::Repository)
    }
}

#[cfg(test)]
#[path = "create_category_command_handler.tests.rs"]
mod tests;

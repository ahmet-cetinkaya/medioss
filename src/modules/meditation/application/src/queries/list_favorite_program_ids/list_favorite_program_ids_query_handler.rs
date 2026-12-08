use std::collections::HashSet;
use std::sync::Arc;

use super::list_favorite_program_ids_query::ListFavoriteProgramIdsQuery;
use super::list_favorite_program_ids_query_validator::ListFavoriteProgramIdsQueryValidator;
use crate::ports::ProgramFavoriteRepository;
use crate::ports::QueryHandler;
use crate::ApplicationError;

pub struct ListFavoriteProgramIdsQueryHandler {
    validator: ListFavoriteProgramIdsQueryValidator,
    program_favorites: Arc<dyn ProgramFavoriteRepository>,
}

impl ListFavoriteProgramIdsQueryHandler {
    pub fn new(program_favorites: Arc<dyn ProgramFavoriteRepository>) -> Self {
        Self {
            validator: ListFavoriteProgramIdsQueryValidator,
            program_favorites,
        }
    }
}

#[async_trait::async_trait]
impl QueryHandler<ListFavoriteProgramIdsQuery> for ListFavoriteProgramIdsQueryHandler {
    type Output = HashSet<i64>;

    async fn handle(
        &self,
        query: ListFavoriteProgramIdsQuery,
    ) -> Result<Self::Output, ApplicationError> {
        self.validator.validate(&query)?;
        self.program_favorites
            .ids_for_user(query.user_id)
            .await
            .map_err(ApplicationError::Repository)
    }
}

#[cfg(test)]
#[path = "list_favorite_program_ids_query_handler.tests.rs"]
mod tests;

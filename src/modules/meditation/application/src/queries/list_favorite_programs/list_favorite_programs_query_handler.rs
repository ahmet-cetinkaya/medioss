use std::sync::Arc;

use super::list_favorite_programs_query::ListFavoriteProgramsQuery;
use super::list_favorite_programs_query_validator::ListFavoriteProgramsQueryValidator;
use crate::ports::QueryHandler;
use crate::ports::{Program, ProgramFavoriteRepository, ProgramRepository};
use crate::ApplicationError;

/// The caller's favorite programs, in name order (matching the program
/// repository's list order).
pub struct ListFavoriteProgramsQueryHandler {
    validator: ListFavoriteProgramsQueryValidator,
    programs: Arc<dyn ProgramRepository>,
    program_favorites: Arc<dyn ProgramFavoriteRepository>,
}

impl ListFavoriteProgramsQueryHandler {
    pub fn new(
        programs: Arc<dyn ProgramRepository>,
        program_favorites: Arc<dyn ProgramFavoriteRepository>,
    ) -> Self {
        Self {
            validator: ListFavoriteProgramsQueryValidator,
            programs,
            program_favorites,
        }
    }
}

#[async_trait::async_trait]
impl QueryHandler<ListFavoriteProgramsQuery> for ListFavoriteProgramsQueryHandler {
    type Output = Vec<Program>;

    async fn handle(
        &self,
        query: ListFavoriteProgramsQuery,
    ) -> Result<Self::Output, ApplicationError> {
        self.validator.validate(&query)?;
        let favorite_ids = self
            .program_favorites
            .ids_for_user(query.user_id)
            .await
            .map_err(ApplicationError::Repository)?;
        let library = self
            .programs
            .list_all()
            .await
            .map_err(ApplicationError::Repository)?;
        let mut listed = Vec::new();
        for program in library {
            if favorite_ids.contains(&program.id) {
                listed.push(program);
            }
        }
        Ok(listed)
    }
}

#[cfg(test)]
#[path = "list_favorite_programs_query_handler.tests.rs"]
mod tests;

use std::sync::Arc;

use kernel::Page;

use super::list_favorite_programs_query::ListFavoriteProgramsQuery;
use super::list_favorite_programs_query_validator::ListFavoriteProgramsQueryValidator;
use crate::ports::QueryHandler;
use crate::ports::{Program, ProgramFavoriteRepository, ProgramRepository};
use crate::services::name_continuation;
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
    type Output = Page<Program>;

    async fn handle(
        &self,
        query: ListFavoriteProgramsQuery,
    ) -> Result<Self::Output, ApplicationError> {
        let cursor = self.validator.cursor(&query)?;
        let favorite_ids = self
            .program_favorites
            .ids_for_user(query.user_id)
            .await
            .map_err(ApplicationError::Repository)?;
        let (mut programs, start) = self
            .programs
            .list_after(cursor.as_ref().map(|(title, id)| (title.as_str(), *id)))
            .await
            .map_err(ApplicationError::Repository)?;
        let following = programs
            .split_off(start)
            .into_iter()
            .filter(|program| favorite_ids.contains(&program.id));
        Ok(Page::take(following, query.limit, |last| {
            name_continuation(&last.title, last.id)
        }))
    }
}

#[cfg(test)]
#[path = "list_favorite_programs_query_handler.tests.rs"]
mod tests;

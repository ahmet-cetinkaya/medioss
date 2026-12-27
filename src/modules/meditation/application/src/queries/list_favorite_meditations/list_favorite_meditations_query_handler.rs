use std::collections::HashMap;
use std::sync::Arc;

use kernel::Page;

use super::favorite_entry::FavoriteEntry;
use super::favorite_program::FavoriteProgram;
use super::list_favorite_meditations_query::ListFavoriteMeditationsQuery;
use super::list_favorite_meditations_query_validator::ListFavoriteMeditationsQueryValidator;
use crate::ports::QueryHandler;
use crate::ports::{
    FavoriteRepository, MeditationRepository, MembershipRepository, ProgramRepository,
};
use crate::services::name_continuation;
use crate::ApplicationError;

/// The caller's favorite meditations, in name order, each
/// with the programs it belongs to.
pub struct ListFavoriteMeditationsQueryHandler {
    validator: ListFavoriteMeditationsQueryValidator,
    meditations: Arc<dyn MeditationRepository>,
    favorites: Arc<dyn FavoriteRepository>,
    memberships: Arc<dyn MembershipRepository>,
    programs: Arc<dyn ProgramRepository>,
}

impl ListFavoriteMeditationsQueryHandler {
    pub fn new(
        meditations: Arc<dyn MeditationRepository>,
        favorites: Arc<dyn FavoriteRepository>,
        memberships: Arc<dyn MembershipRepository>,
        programs: Arc<dyn ProgramRepository>,
    ) -> Self {
        Self {
            validator: ListFavoriteMeditationsQueryValidator,
            meditations,
            favorites,
            memberships,
            programs,
        }
    }

    /// Meditation id -> the programs it belongs to, in the order of the program list
    /// (by title).
    async fn programs_by_meditation(
        &self,
    ) -> Result<HashMap<i64, Vec<FavoriteProgram>>, ApplicationError> {
        let mut grouped: HashMap<i64, Vec<FavoriteProgram>> = HashMap::new();
        for program in self
            .programs
            .list_all()
            .await
            .map_err(ApplicationError::Repository)?
        {
            let members = self
                .memberships
                .list_by_program(program.id)
                .await
                .map_err(ApplicationError::Repository)?;
            for membership in members {
                let label = FavoriteProgram {
                    id: program.id,
                    title: program.title.clone(),
                };
                grouped
                    .entry(membership.meditation_id)
                    .or_default()
                    .push(label);
            }
        }
        Ok(grouped)
    }
}

#[async_trait::async_trait]
impl QueryHandler<ListFavoriteMeditationsQuery> for ListFavoriteMeditationsQueryHandler {
    type Output = Page<FavoriteEntry>;

    async fn handle(
        &self,
        query: ListFavoriteMeditationsQuery,
    ) -> Result<Self::Output, ApplicationError> {
        let cursor = self.validator.cursor(&query)?;
        let favorite_ids = self
            .favorites
            .ids_for_user(query.user_id)
            .await
            .map_err(ApplicationError::Repository)?;
        let (mut library, start) = self
            .meditations
            .list_after(cursor.as_ref().map(|(name, id)| (name.as_str(), *id)))
            .await
            .map_err(ApplicationError::Repository)?;
        // Favorite rows are not cascaded away on every path, so a favorite
        // whose meditation is gone is skipped rather than failing the list.
        let mut programs = self.programs_by_meditation().await?;
        let following = library
            .split_off(start)
            .into_iter()
            .filter(|meditation| favorite_ids.contains(&meditation.id()))
            .map(|meditation| FavoriteEntry {
                programs: programs.remove(&meditation.id()).unwrap_or_default(),
                meditation,
            });
        Ok(Page::take(following, query.limit, |last| {
            name_continuation(last.meditation.name(), last.meditation.id())
        }))
    }
}

#[cfg(test)]
#[path = "list_favorite_meditations_query_handler.tests.rs"]
mod tests;

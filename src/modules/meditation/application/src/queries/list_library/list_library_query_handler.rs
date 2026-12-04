use std::collections::HashMap;
use std::sync::Arc;

use super::library_entry::{LibraryEntry, LibraryProgram, LibraryTag};
use super::list_library_query::ListLibraryQuery;
use super::list_library_query_validator::ListLibraryQueryValidator;
use super::matches::matches;
use super::search_index::SearchIndex;
use crate::ports::QueryHandler;
use crate::ports::{
    CategoryRepository, MeditationRepository, MembershipRepository, ProgramRepository,
    TagRepository,
};
use crate::services::offered_tags;
use crate::ApplicationError;

pub struct ListLibraryQueryHandler {
    meditations: Arc<dyn MeditationRepository>,
    memberships: Arc<dyn MembershipRepository>,
    programs: Arc<dyn ProgramRepository>,
    categories: Arc<dyn CategoryRepository>,
    tags: Arc<dyn TagRepository>,
    validator: ListLibraryQueryValidator,
}

impl ListLibraryQueryHandler {
    pub fn new(
        meditations: Arc<dyn MeditationRepository>,
        memberships: Arc<dyn MembershipRepository>,
        programs: Arc<dyn ProgramRepository>,
        categories: Arc<dyn CategoryRepository>,
        tags: Arc<dyn TagRepository>,
    ) -> Self {
        Self {
            meditations,
            memberships,
            programs,
            categories,
            tags,
            validator: ListLibraryQueryValidator,
        }
    }
}

#[async_trait::async_trait]
impl QueryHandler<ListLibraryQuery> for ListLibraryQueryHandler {
    type Output = Vec<LibraryEntry>;

    async fn handle(&self, query: ListLibraryQuery) -> Result<Self::Output, ApplicationError> {
        self.validator.validate(&query)?;
        let library = self
            .meditations
            .list_all()
            .await
            .map_err(ApplicationError::Repository)?;
        let library = if let Some(search) = self.validator.non_blank_search(&query) {
            let index = SearchIndex::build(
                self.memberships.as_ref(),
                self.programs.as_ref(),
                self.categories.as_ref(),
            )
            .await?;
            library
                .into_iter()
                .filter(|meditation| matches(search, &index.haystack_for(meditation)))
                .collect()
        } else {
            library
        };
        let offered = offered_tags(self.meditations.as_ref(), self.tags.as_ref()).await?;
        let library = self.filter_by_duration_and_tags(library, &query, &offered);
        // Home-program decoration ships with the library list so the client
        // renders program links without a second request.
        let homes = self
            .memberships
            .home_programs()
            .await
            .map_err(ApplicationError::Repository)?;
        // Every program each meditation belongs to, for list cards that name
        // all memberships.
        let programs_by_meditation = self.programs_by_meditation().await?;
        Ok(library
            .into_iter()
            .map(|meditation| {
                let home = homes.get(&meditation.id()).copied();
                LibraryEntry {
                    program_id: home.map(|(id, _)| id),
                    program_has_cover: home.map(|(_, has_cover)| has_cover).unwrap_or(false),
                    programs: programs_by_meditation
                        .get(&meditation.id())
                        .cloned()
                        .unwrap_or_default(),
                    tags: tags_for(meditation.id(), &offered),
                    meditation,
                }
            })
            .collect())
    }
}

impl ListLibraryQueryHandler {
    /// Keeps the meditations in the chosen band that carry every chosen tag.
    /// A chosen tag that is not offered is ignored, never an empty result.
    fn filter_by_duration_and_tags(
        &self,
        library: Vec<meditation_domain::Meditation>,
        query: &ListLibraryQuery,
        offered: &crate::services::OfferedTags,
    ) -> Vec<meditation_domain::Meditation> {
        let chosen: Vec<i64> = query
            .tag_ids
            .iter()
            .copied()
            .filter(|id| offered.tags.iter().any(|tag| tag.id == *id))
            .collect();
        library
            .into_iter()
            .filter(|meditation| {
                query
                    .duration
                    .is_none_or(|band| band.contains(meditation.duration_ms()))
            })
            .filter(|meditation| {
                let carried = offered.links.get(&meditation.id());
                chosen
                    .iter()
                    .all(|id| carried.is_some_and(|ids| ids.contains(id)))
            })
            .collect()
    }

    /// Meditation id -> the programs it belongs to, earliest membership first.
    async fn programs_by_meditation(
        &self,
    ) -> Result<HashMap<i64, Vec<LibraryProgram>>, ApplicationError> {
        let mut joined = Vec::new();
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
                joined.push((
                    membership.added_at,
                    membership.meditation_id,
                    LibraryProgram {
                        id: program.id,
                        title: program.title.clone(),
                    },
                ));
            }
        }
        joined.sort_by_key(|(added_at, _, label)| (*added_at, label.id));
        let mut grouped: HashMap<i64, Vec<LibraryProgram>> = HashMap::new();
        for (_, meditation_id, label) in joined {
            grouped.entry(meditation_id).or_default().push(label);
        }
        Ok(grouped)
    }
}

fn tags_for(meditation_id: i64, offered: &crate::services::OfferedTags) -> Vec<LibraryTag> {
    let Some(ids) = offered.links.get(&meditation_id) else {
        return Vec::new();
    };
    offered
        .tags
        .iter()
        .filter(|tag| ids.contains(&tag.id))
        .map(|tag| LibraryTag {
            id: tag.id,
            name: tag.name.clone(),
        })
        .collect()
}

#[cfg(test)]
#[path = "list_library_query_handler.tests.rs"]
mod tests;

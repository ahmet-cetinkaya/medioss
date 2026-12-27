use std::collections::HashMap;
use std::sync::Arc;

use kernel::Page;

use super::library_entry::{LibraryEntry, LibraryProgram, LibraryTag};
use super::library_membership::LibraryMembership;
use super::library_page::LibraryPage;
use super::list_library_query::ListLibraryQuery;
use super::list_library_query_validator::ListLibraryQueryValidator;
use super::matches::matches;
use super::search_index::SearchIndex;
use crate::ports::QueryHandler;
use crate::ports::{
    CategoryRepository, MeditationRepository, MembershipRepository, ProgramRepository,
    TagRepository,
};
use crate::services::{name_continuation, offered_tags};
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
    type Output = LibraryPage;

    async fn handle(&self, query: ListLibraryQuery) -> Result<Self::Output, ApplicationError> {
        let cursor = self.validator.cursor(&query)?;
        let (library, start) = self
            .meditations
            .list_after(cursor.as_ref().map(|(name, id)| (name.as_str(), *id)))
            .await
            .map_err(ApplicationError::Repository)?;
        let offered = offered_tags(self.meditations.as_ref(), self.tags.as_ref()).await?;
        let programs_by_meditation = self.programs_by_meditation().await?;
        let index = match self.validator.non_blank_search(&query) {
            Some(search) => Some((
                search,
                SearchIndex::build(
                    self.memberships.as_ref(),
                    self.programs.as_ref(),
                    self.categories.as_ref(),
                )
                .await?,
            )),
            None => None,
        };
        let chosen = chosen_tags(&query, &offered);
        // Every match is counted, also those before the continuation.
        let matching: Vec<(usize, meditation_domain::Meditation)> = library
            .into_iter()
            .enumerate()
            .filter(|(_, meditation)| {
                is_member_wanted(
                    query.membership,
                    programs_by_meditation.get(&meditation.id()),
                ) && carries_all(offered.links.get(&meditation.id()), &chosen)
                    && index.as_ref().is_none_or(|(search, index)| {
                        matches(search, &index.haystack_for(meditation))
                    })
            })
            .collect();
        let total = matching.len();
        // Home-program decoration ships with the library list so the client
        // renders program links without a second request.
        let homes = self
            .memberships
            .home_programs()
            .await
            .map_err(ApplicationError::Repository)?;
        let following = matching
            .into_iter()
            .filter(|(position, _)| *position >= start)
            .map(|(_, meditation)| {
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
            });
        let page = Page::take(following, query.limit, |last| {
            name_continuation(last.meditation.name(), last.meditation.id())
        });
        Ok(LibraryPage { page, total })
    }
}

/// The chosen tags that are offered. Another one is ignored, never an empty
/// result.
fn chosen_tags(query: &ListLibraryQuery, offered: &crate::services::OfferedTags) -> Vec<i64> {
    query
        .tag_ids
        .iter()
        .copied()
        .filter(|id| offered.tags.iter().any(|tag| tag.id == *id))
        .collect()
}

fn carries_all(carried: Option<&Vec<i64>>, chosen: &[i64]) -> bool {
    chosen
        .iter()
        .all(|id| carried.is_some_and(|ids| ids.contains(id)))
}

fn is_member_wanted(wanted: LibraryMembership, programs: Option<&Vec<LibraryProgram>>) -> bool {
    match wanted {
        LibraryMembership::Any => true,
        LibraryMembership::Unassigned => programs.is_none_or(Vec::is_empty),
        LibraryMembership::NotInProgram(program_id) => {
            programs.is_none_or(|held| held.iter().all(|program| program.id != program_id))
        }
    }
}

impl ListLibraryQueryHandler {
    /// Meditation id -> the programs it belongs to, in the order of the program list
    /// (by title).
    async fn programs_by_meditation(
        &self,
    ) -> Result<HashMap<i64, Vec<LibraryProgram>>, ApplicationError> {
        let mut grouped: HashMap<i64, Vec<LibraryProgram>> = HashMap::new();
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
                grouped
                    .entry(membership.meditation_id)
                    .or_default()
                    .push(LibraryProgram {
                        id: program.id,
                        title: program.title.clone(),
                    });
            }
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

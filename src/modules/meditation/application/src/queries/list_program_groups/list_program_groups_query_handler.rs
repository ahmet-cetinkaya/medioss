use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use kernel::{Continuation, Page, PageLimit};

use super::list_program_groups_query::ListProgramGroupsQuery;
use super::list_program_groups_query_validator::ListProgramGroupsQueryValidator;
use super::program_group::ProgramGroup;
use crate::ports::{
    Category, CategoryRepository, MembershipRepository, PlaybackStateRepository, ProgramRepository,
    QueryHandler,
};
use crate::queries::list_programs::{ListedProgram, ProgramState};
use crate::services::{program_continuation, ProgramProgress};
use crate::ApplicationError;

pub struct ListProgramGroupsQueryHandler {
    programs: Arc<dyn ProgramRepository>,
    categories: Arc<dyn CategoryRepository>,
    memberships: Arc<dyn MembershipRepository>,
    playback: Arc<dyn PlaybackStateRepository>,
    validator: ListProgramGroupsQueryValidator,
}

impl ListProgramGroupsQueryHandler {
    pub fn new(
        programs: Arc<dyn ProgramRepository>,
        categories: Arc<dyn CategoryRepository>,
        memberships: Arc<dyn MembershipRepository>,
        playback: Arc<dyn PlaybackStateRepository>,
    ) -> Self {
        Self {
            programs,
            categories,
            memberships,
            playback,
            validator: ListProgramGroupsQueryValidator,
        }
    }

    /// The programs the caller asked for, by category and then by title.
    async fn programs_by_category(
        &self,
        query: &ListProgramGroupsQuery,
    ) -> Result<HashMap<Option<i64>, Vec<ListedProgram>>, ApplicationError> {
        let programs = self
            .programs
            .list_all()
            .await
            .map_err(ApplicationError::Repository)?;
        let known: HashSet<i64> = self
            .categories
            .list_all()
            .await
            .map_err(ApplicationError::Repository)?
            .into_iter()
            .map(|category| category.id)
            .collect();
        let progress = ProgramProgress::load(
            self.memberships.as_ref(),
            self.playback.as_ref(),
            query.user_id,
        )
        .await?;
        let mut grouped: HashMap<Option<i64>, Vec<ListedProgram>> = HashMap::new();
        for program in programs {
            let listed = ListedProgram {
                progress: progress.of(program.id),
                program,
            };
            if query
                .state
                .is_some_and(|state| ProgramState::of(listed.progress) != state)
            {
                continue;
            }
            let category = listed.program.category_id.filter(|id| known.contains(id));
            grouped.entry(category).or_default().push(listed);
        }
        Ok(grouped)
    }
}

#[async_trait::async_trait]
impl QueryHandler<ListProgramGroupsQuery> for ListProgramGroupsQueryHandler {
    type Output = Page<ProgramGroup>;

    async fn handle(
        &self,
        query: ListProgramGroupsQuery,
    ) -> Result<Self::Output, ApplicationError> {
        let cursor = self.validator.cursor(&query)?;
        let mut grouped = self.programs_by_category(&query).await?;
        let (mut categories, start) = self
            .categories
            .list_after(cursor.as_ref().map(|(name, id)| (name.as_str(), *id)))
            .await
            .map_err(ApplicationError::Repository)?;
        let following = categories
            .split_off(start)
            .into_iter()
            .map(Some)
            .chain(std::iter::once(None));
        let row_limit = query.row_limit;
        let rows = following.filter_map(|category| {
            let programs = grouped.remove(&category.as_ref().map(|category| category.id))?;
            Some(row(category, programs, row_limit))
        });
        Ok(Page::take(rows, query.limit, row_continuation))
    }
}

fn row(category: Option<Category>, programs: Vec<ListedProgram>, limit: PageLimit) -> ProgramGroup {
    ProgramGroup {
        category,
        programs: Page::take(programs, limit, |last| program_continuation(&last.program)),
    }
}

fn row_continuation(last: &ProgramGroup) -> Continuation {
    // The uncategorized row is the last one there is, so no batch follows it.
    let (name, id) = last
        .category
        .as_ref()
        .map_or((String::new(), 0), |category| {
            (category.name.clone(), category.id)
        });
    Continuation::new([name, id.to_string()])
}

#[cfg(test)]
#[path = "list_program_groups_query_handler.tests.rs"]
mod tests;

use std::collections::HashMap;
use std::sync::Arc;

use kernel::Page;

use super::list_programs_query::ListProgramsQuery;
use super::list_programs_query_validator::ListProgramsQueryValidator;
use super::program_cursor::ProgramCursor;
use super::{CategoryFilter, ListedProgram, ProgramOrder, ProgramState};
use crate::ports::{
    Category, CategoryRepository, MembershipRepository, PlaybackStateRepository, Program,
    ProgramRepository, QueryHandler,
};
use crate::queries::list_library::matches::matches;
use crate::services::ProgramProgress;
use crate::ApplicationError;

pub struct ListProgramsQueryHandler {
    programs: Arc<dyn ProgramRepository>,
    categories: Arc<dyn CategoryRepository>,
    memberships: Arc<dyn MembershipRepository>,
    playback: Arc<dyn PlaybackStateRepository>,
    validator: ListProgramsQueryValidator,
}

impl ListProgramsQueryHandler {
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
            validator: ListProgramsQueryValidator,
        }
    }

    /// The programs that follow the continuation in title order, or in
    /// category order together with the categories that order them.
    async fn following(
        &self,
        query: &ListProgramsQuery,
        cursor: Option<&ProgramCursor>,
    ) -> Result<(Vec<Program>, Vec<Category>), ApplicationError> {
        let (mut programs, title_start) = self
            .programs
            .list_after(cursor.map(|cursor| (cursor.title.as_str(), cursor.id)))
            .await
            .map_err(ApplicationError::Repository)?;
        if query.order == ProgramOrder::Title {
            return Ok((programs.split_off(title_start), Vec::new()));
        }
        let category_key = cursor
            .and_then(|cursor| cursor.category.as_ref())
            .map(|(name, id)| (name.as_str(), *id));
        let (categories, after_category) = self
            .categories
            .list_after(category_key)
            .await
            .map_err(ApplicationError::Repository)?;
        let grouped = GroupedOrder::new(&categories);
        let resume = cursor.map(|cursor| grouped.resume_point(cursor, after_category));
        let mut following: Vec<(usize, Program)> = programs
            .into_iter()
            .enumerate()
            .map(|(title_index, program)| (title_index, grouped.rank_of(&program), program))
            .filter(|(title_index, rank, _)| {
                resume.is_none_or(|resume| resume.admits(*rank, *title_index >= title_start))
            })
            .map(|(_, rank, program)| (rank, program))
            .collect();
        // Stable, so title order holds inside each category.
        following.sort_by_key(|(rank, _)| *rank);
        let programs = following.into_iter().map(|(_, program)| program).collect();
        Ok((programs, categories))
    }
}

/// Category order: each category's place, then the programs without one.
struct GroupedOrder<'a> {
    categories: &'a [Category],
    ranks: HashMap<i64, usize>,
}

impl<'a> GroupedOrder<'a> {
    fn new(categories: &'a [Category]) -> Self {
        let ranks = categories
            .iter()
            .enumerate()
            .map(|(rank, category)| (category.id, rank))
            .collect();
        Self { categories, ranks }
    }

    fn rank_of(&self, program: &Program) -> usize {
        program
            .category_id
            .and_then(|id| self.ranks.get(&id).copied())
            .unwrap_or(self.categories.len())
    }

    /// Where the list goes on. `after_category` is the first category that
    /// sorts after the cursor's; the cursor's own group is still open only
    /// when it is the one right before that.
    fn resume_point(&self, cursor: &ProgramCursor, after_category: usize) -> ResumePoint {
        let Some((_, id)) = &cursor.category else {
            let uncategorized = self.categories.len();
            return ResumePoint {
                open_group: Some(uncategorized),
                next_group: uncategorized,
            };
        };
        let open_group = after_category
            .checked_sub(1)
            .filter(|&rank| self.categories[rank].id == *id);
        ResumePoint {
            open_group,
            next_group: after_category,
        }
    }
}

#[derive(Clone, Copy)]
struct ResumePoint {
    /// The group the last batch ended inside, when it can be continued.
    open_group: Option<usize>,
    /// The first group that has not been listed at all.
    next_group: usize,
}

impl ResumePoint {
    fn admits(self, rank: usize, after_cursor_title: bool) -> bool {
        if self.open_group == Some(rank) {
            after_cursor_title
        } else {
            rank >= self.next_group
        }
    }
}

#[async_trait::async_trait]
impl QueryHandler<ListProgramsQuery> for ListProgramsQueryHandler {
    type Output = Page<ListedProgram>;

    async fn handle(&self, query: ListProgramsQuery) -> Result<Self::Output, ApplicationError> {
        let cursor = self.validator.cursor(&query)?;
        let (programs, categories) = self.following(&query, cursor.as_ref()).await?;
        let progress = ProgramProgress::load(
            self.memberships.as_ref(),
            self.playback.as_ref(),
            query.user_id,
        )
        .await?;
        let matching = programs
            .into_iter()
            .filter(|program| is_wanted(program, &query, &progress))
            .map(|program| ListedProgram {
                progress: progress.of(program.id),
                program,
            });
        let names: HashMap<i64, &str> = categories
            .iter()
            .map(|category| (category.id, category.name.as_str()))
            .collect();
        Ok(Page::take(matching, query.limit, |last| {
            let category = last
                .program
                .category_id
                .and_then(|id| names.get(&id).map(|name| (*name, id)));
            ProgramCursor::of(&last.program, category)
        }))
    }
}

fn is_wanted(program: &Program, query: &ListProgramsQuery, progress: &ProgramProgress) -> bool {
    let in_category = match query.category {
        None => true,
        Some(CategoryFilter::Category(id)) => program.category_id == Some(id),
        Some(CategoryFilter::Uncategorized) => program.category_id.is_none(),
    };
    in_category
        && query
            .state
            .is_none_or(|state| ProgramState::of(progress.of(program.id)) == state)
        && query
            .search
            .as_deref()
            .is_none_or(|text| matches(text, &program.title))
        && query
            .not_containing
            .is_none_or(|meditation_id| !progress.holds(program.id, meditation_id))
}

#[cfg(test)]
#[path = "list_programs_query_handler.tests.rs"]
mod tests;

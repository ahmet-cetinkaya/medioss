use kernel::{Continuation, PageLimit, UserId};

use super::{CategoryFilter, ProgramOrder, ProgramState};

#[derive(Debug, Clone)]
pub struct ListProgramsQuery {
    pub user_id: UserId,
    pub limit: PageLimit,
    pub after: Option<Continuation>,
    pub state: Option<ProgramState>,
    pub category: Option<CategoryFilter>,
    /// Matched against the title as the Library search matches names.
    pub search: Option<String>,
    pub order: ProgramOrder,
    /// Leaves out every program that already holds this meditation.
    pub not_containing: Option<i64>,
}

impl ListProgramsQuery {
    /// The first batch of every program, by title.
    pub fn first_batch(user_id: UserId) -> Self {
        Self {
            user_id,
            limit: PageLimit::default(),
            after: None,
            state: None,
            category: None,
            search: None,
            order: ProgramOrder::Title,
            not_containing: None,
        }
    }
}

#[cfg(test)]
#[path = "list_programs_query.tests.rs"]
mod tests;

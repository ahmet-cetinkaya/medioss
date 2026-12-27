use super::list_programs_query::ListProgramsQuery;
use super::program_cursor::ProgramCursor;
use super::ProgramOrder;
use crate::ApplicationError;

const UNREADABLE_CONTINUATION: &str = "unreadable list continuation";

#[derive(Debug, Default, Clone, Copy)]
pub struct ListProgramsQueryValidator;

impl ListProgramsQueryValidator {
    pub fn validate(&self, query: &ListProgramsQuery) -> Result<(), ApplicationError> {
        self.cursor(query).map(|_| ())
    }

    /// The position to continue from. A continuation of the other order is as
    /// unreadable as a damaged one.
    pub(crate) fn cursor(
        &self,
        query: &ListProgramsQuery,
    ) -> Result<Option<ProgramCursor>, ApplicationError> {
        let Some(continuation) = &query.after else {
            return Ok(None);
        };
        let cursor = ProgramCursor::parse(continuation)
            .map_err(|_| ApplicationError::InvalidInput(UNREADABLE_CONTINUATION))?;
        if query.order == ProgramOrder::Title && cursor.category.is_some() {
            return Err(ApplicationError::InvalidInput(UNREADABLE_CONTINUATION));
        }
        Ok(Some(cursor))
    }
}

#[cfg(test)]
#[path = "list_programs_query_validator.tests.rs"]
mod tests;

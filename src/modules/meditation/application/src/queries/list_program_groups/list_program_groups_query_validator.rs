use super::list_program_groups_query::ListProgramGroupsQuery;
use crate::ApplicationError;

const UNREADABLE_CONTINUATION: &str = "unreadable list continuation";

#[derive(Debug, Default, Clone, Copy)]
pub struct ListProgramGroupsQueryValidator;

impl ListProgramGroupsQueryValidator {
    pub fn validate(&self, query: &ListProgramGroupsQuery) -> Result<(), ApplicationError> {
        self.cursor(query).map(|_| ())
    }

    /// The name and id of the last category row already shown.
    pub(crate) fn cursor(
        &self,
        query: &ListProgramGroupsQuery,
    ) -> Result<Option<(String, i64)>, ApplicationError> {
        let Some(continuation) = &query.after else {
            return Ok(None);
        };
        let unreadable = || ApplicationError::InvalidInput(UNREADABLE_CONTINUATION);
        let [name, id] = continuation.fields().map_err(|_| unreadable())?;
        let id = id.parse().map_err(|_| unreadable())?;
        Ok(Some((name.to_owned(), id)))
    }
}

#[cfg(test)]
#[path = "list_program_groups_query_validator.tests.rs"]
mod tests;

use super::list_categories_query::ListCategoriesQuery;
use crate::ApplicationError;

const UNREADABLE_CONTINUATION: &str = "unreadable list continuation";

#[derive(Debug, Default, Clone, Copy)]
pub struct ListCategoriesQueryValidator;

impl ListCategoriesQueryValidator {
    pub fn validate(&self, query: &ListCategoriesQuery) -> Result<(), ApplicationError> {
        self.cursor(query).map(|_| ())
    }

    /// The name and id of the last category already returned.
    pub(crate) fn cursor(
        &self,
        query: &ListCategoriesQuery,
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
#[path = "list_categories_query_validator.tests.rs"]
mod tests;

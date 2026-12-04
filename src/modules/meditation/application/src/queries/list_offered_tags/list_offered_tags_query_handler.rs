use std::sync::Arc;

use super::list_offered_tags_query::ListOfferedTagsQuery;
use super::list_offered_tags_query_validator::ListOfferedTagsQueryValidator;
use crate::ports::{MeditationRepository, QueryHandler, Tag, TagRepository};
use crate::services::offered_tags;
use crate::ApplicationError;

/// The tags the Library offers a member: only those in use on a meditation
/// the member can list (spec 0014, FR-015).
pub struct ListOfferedTagsQueryHandler {
    meditations: Arc<dyn MeditationRepository>,
    tags: Arc<dyn TagRepository>,
    validator: ListOfferedTagsQueryValidator,
}

impl ListOfferedTagsQueryHandler {
    pub fn new(meditations: Arc<dyn MeditationRepository>, tags: Arc<dyn TagRepository>) -> Self {
        Self {
            meditations,
            tags,
            validator: ListOfferedTagsQueryValidator,
        }
    }
}

#[async_trait::async_trait]
impl QueryHandler<ListOfferedTagsQuery> for ListOfferedTagsQueryHandler {
    type Output = Vec<Tag>;

    async fn handle(&self, query: ListOfferedTagsQuery) -> Result<Self::Output, ApplicationError> {
        self.validator.validate(&query)?;
        Ok(offered_tags(self.meditations.as_ref(), self.tags.as_ref())
            .await?
            .tags)
    }
}

#[cfg(test)]
#[path = "list_offered_tags_query_handler.tests.rs"]
mod tests;

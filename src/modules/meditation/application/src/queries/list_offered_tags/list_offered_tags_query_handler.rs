use std::sync::Arc;

use kernel::Page;

use super::list_offered_tags_query::ListOfferedTagsQuery;
use super::list_offered_tags_query_validator::ListOfferedTagsQueryValidator;
use crate::ports::{MeditationRepository, QueryHandler, Tag, TagRepository};
use crate::services::{name_continuation, tags_in_use};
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
    type Output = Page<Tag>;

    async fn handle(&self, query: ListOfferedTagsQuery) -> Result<Self::Output, ApplicationError> {
        let cursor = self.validator.cursor(&query)?;
        let (mut tags, start) = self
            .tags
            .list_after(cursor.as_ref().map(|(name, id)| (name.as_str(), *id)))
            .await
            .map_err(ApplicationError::Repository)?;
        let following = tags.split_off(start);
        let (offered, _) =
            tags_in_use(self.meditations.as_ref(), self.tags.as_ref(), Ok(following)).await?;
        Ok(Page::take(offered, query.limit, |last| {
            name_continuation(&last.name, last.id)
        }))
    }
}

#[cfg(test)]
#[path = "list_offered_tags_query_handler.tests.rs"]
mod tests;

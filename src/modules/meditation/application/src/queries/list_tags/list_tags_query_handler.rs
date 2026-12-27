use std::sync::Arc;

use kernel::Page;

use super::list_tags_query::ListTagsQuery;
use super::list_tags_query_validator::ListTagsQueryValidator;
use super::tag_with_count::TagWithCount;
use crate::ports::{QueryHandler, TagRepository};
use crate::services::name_continuation;
use crate::ApplicationError;

/// Every tag with its meditation count, unused tags included (admin view).
pub struct ListTagsQueryHandler {
    tags: Arc<dyn TagRepository>,
    validator: ListTagsQueryValidator,
}

impl ListTagsQueryHandler {
    pub fn new(tags: Arc<dyn TagRepository>) -> Self {
        Self {
            tags,
            validator: ListTagsQueryValidator,
        }
    }
}

#[async_trait::async_trait]
impl QueryHandler<ListTagsQuery> for ListTagsQueryHandler {
    type Output = Page<TagWithCount>;

    async fn handle(&self, query: ListTagsQuery) -> Result<Self::Output, ApplicationError> {
        let cursor = self.validator.cursor(&query)?;
        let links = self
            .tags
            .links_by_meditation()
            .await
            .map_err(ApplicationError::Repository)?;
        let (mut tags, start) = self
            .tags
            .list_after(cursor.as_ref().map(|(name, id)| (name.as_str(), *id)))
            .await
            .map_err(ApplicationError::Repository)?;
        let following = tags.split_off(start).into_iter().map(|tag| TagWithCount {
            meditation_count: links.values().filter(|ids| ids.contains(&tag.id)).count(),
            id: tag.id,
            name: tag.name,
        });
        Ok(Page::take(following, query.limit, |last| {
            name_continuation(&last.name, last.id)
        }))
    }
}

#[cfg(test)]
#[path = "list_tags_query_handler.tests.rs"]
mod tests;

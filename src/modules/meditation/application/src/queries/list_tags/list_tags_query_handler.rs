use std::sync::Arc;

use super::list_tags_query::ListTagsQuery;
use super::list_tags_query_validator::ListTagsQueryValidator;
use super::tag_with_count::TagWithCount;
use crate::ports::{QueryHandler, TagRepository};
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
    type Output = Vec<TagWithCount>;

    async fn handle(&self, query: ListTagsQuery) -> Result<Self::Output, ApplicationError> {
        self.validator.validate(&query)?;
        let links = self
            .tags
            .links_by_meditation()
            .await
            .map_err(ApplicationError::Repository)?;
        let tags = self
            .tags
            .list_all()
            .await
            .map_err(ApplicationError::Repository)?;
        Ok(tags
            .into_iter()
            .map(|tag| TagWithCount {
                meditation_count: links.values().filter(|ids| ids.contains(&tag.id)).count(),
                id: tag.id,
                name: tag.name,
            })
            .collect())
    }
}

#[cfg(test)]
#[path = "list_tags_query_handler.tests.rs"]
mod tests;

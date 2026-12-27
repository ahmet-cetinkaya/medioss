use std::collections::HashMap;
use std::sync::Arc;

use kernel::Page;

use super::list_categories_query::ListCategoriesQuery;
use super::list_categories_query_validator::ListCategoriesQueryValidator;
use super::{CategoryList, CategoryWithCount};
use crate::ports::CategoryRepository;
use crate::ports::ProgramRepository;
use crate::ports::QueryHandler;
use crate::services::name_continuation;
use crate::ApplicationError;

pub struct ListCategoriesQueryHandler {
    categories: Arc<dyn CategoryRepository>,
    programs: Arc<dyn ProgramRepository>,
    validator: ListCategoriesQueryValidator,
}

impl ListCategoriesQueryHandler {
    pub fn new(
        categories: Arc<dyn CategoryRepository>,
        programs: Arc<dyn ProgramRepository>,
    ) -> Self {
        Self {
            categories,
            programs,
            validator: ListCategoriesQueryValidator,
        }
    }

    /// Programs per category id; `None` counts those without one.
    async fn program_counts(&self) -> Result<HashMap<Option<i64>, usize>, ApplicationError> {
        let programs = self
            .programs
            .list_all()
            .await
            .map_err(ApplicationError::Repository)?;
        let mut counts = HashMap::new();
        for program in programs {
            *counts.entry(program.category_id).or_insert(0) += 1;
        }
        Ok(counts)
    }
}

#[async_trait::async_trait]
impl QueryHandler<ListCategoriesQuery> for ListCategoriesQueryHandler {
    type Output = CategoryList;

    async fn handle(&self, query: ListCategoriesQuery) -> Result<Self::Output, ApplicationError> {
        let cursor = self.validator.cursor(&query)?;
        let (mut categories, start) = self
            .categories
            .list_after(cursor.as_ref().map(|(name, id)| (name.as_str(), *id)))
            .await
            .map_err(ApplicationError::Repository)?;
        let counts = self.program_counts().await?;
        let count_of = |id: Option<i64>| counts.get(&id).copied().unwrap_or(0);
        let following = categories.split_off(start).into_iter().map(|category| {
            let program_count = count_of(Some(category.id));
            CategoryWithCount {
                category,
                program_count,
            }
        });
        let page = Page::take(following, query.limit, |last| {
            name_continuation(&last.category.name, last.category.id)
        });
        Ok(CategoryList {
            page,
            uncategorized_count: count_of(None),
        })
    }
}

#[cfg(test)]
#[path = "list_categories_query_handler.tests.rs"]
mod tests;

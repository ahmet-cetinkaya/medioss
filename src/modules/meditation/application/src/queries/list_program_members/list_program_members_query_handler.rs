use std::sync::Arc;

use super::list_program_members_query::ListProgramMembersQuery;
use super::list_program_members_query_validator::ListProgramMembersQueryValidator;
use super::ProgramMember;
use crate::ports::MembershipRepository;
use crate::ports::ProgramRepository;
use crate::ports::QueryHandler;
use crate::ports::TagRepository;
use crate::ApplicationError;

pub struct ListProgramMembersQueryHandler {
    programs: Arc<dyn ProgramRepository>,
    memberships: Arc<dyn MembershipRepository>,
    tags: Arc<dyn TagRepository>,
    validator: ListProgramMembersQueryValidator,
}

impl ListProgramMembersQueryHandler {
    pub fn new(
        programs: Arc<dyn ProgramRepository>,
        memberships: Arc<dyn MembershipRepository>,
        tags: Arc<dyn TagRepository>,
    ) -> Self {
        Self {
            programs,
            memberships,
            tags,
            validator: ListProgramMembersQueryValidator,
        }
    }
}

#[async_trait::async_trait]
impl QueryHandler<ListProgramMembersQuery> for ListProgramMembersQueryHandler {
    type Output = Vec<ProgramMember>;

    async fn handle(
        &self,
        query: ListProgramMembersQuery,
    ) -> Result<Self::Output, ApplicationError> {
        self.validator.validate(&query)?;
        // A missing program is 404, not an empty list (matches the route's
        // previous existence gate).
        if self
            .programs
            .find_by_id(query.program_id)
            .await
            .map_err(ApplicationError::Repository)?
            .is_none()
        {
            return Err(ApplicationError::NotFound);
        }
        // Ordered by `position` (spec FR-027).
        let memberships = self
            .memberships
            .list_by_program(query.program_id)
            .await
            .map_err(ApplicationError::Repository)?;
        let tags = self
            .tags
            .list_all()
            .await
            .map_err(ApplicationError::Repository)?;
        let links = self
            .tags
            .links_by_meditation()
            .await
            .map_err(ApplicationError::Repository)?;
        Ok(memberships
            .into_iter()
            .map(|membership| {
                let carried = links.get(&membership.meditation_id);
                let tags = tags
                    .iter()
                    .filter(|tag| carried.is_some_and(|ids| ids.contains(&tag.id)))
                    .cloned()
                    .collect();
                ProgramMember { membership, tags }
            })
            .collect())
    }
}

#[cfg(test)]
#[path = "list_program_members_query_handler.tests.rs"]
mod tests;

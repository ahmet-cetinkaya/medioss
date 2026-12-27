use std::sync::Arc;

use kernel::{Continuation, Page};

use super::list_program_members_query::ListProgramMembersQuery;
use super::list_program_members_query_validator::ListProgramMembersQueryValidator;
use super::{MemberPage, ProgramMember};
use crate::ports::ProgramRepository;
use crate::ports::QueryHandler;
use crate::ports::TagRepository;
use crate::ports::{Membership, MembershipRepository};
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
    type Output = MemberPage;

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
        // One more than the batch, to know whether more follow.
        let remaining = self
            .memberships
            .list_page(
                query.program_id,
                member_key(query.after.as_ref())?,
                query.limit.get() + 1,
            )
            .await
            .map_err(ApplicationError::Repository)?;
        let total = self
            .memberships
            .count_by_program(query.program_id)
            .await
            .map_err(ApplicationError::Repository)?;
        let page = Page::take(remaining, query.limit, |member| {
            Continuation::new([member.position.to_string(), member.id.to_string()])
        });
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
        let page = page.map(|membership: Membership| {
            let carried = links.get(&membership.meditation_id);
            let tags = tags
                .iter()
                .filter(|tag| carried.is_some_and(|ids| ids.contains(&tag.id)))
                .cloned()
                .collect();
            ProgramMember { membership, tags }
        });
        Ok(MemberPage { page, total })
    }
}

fn member_key(after: Option<&Continuation>) -> Result<Option<(i64, i64)>, ApplicationError> {
    let Some(continuation) = after else {
        return Ok(None);
    };
    let unreadable = || ApplicationError::InvalidInput("unreadable list continuation");
    let [position, id] = continuation.fields().map_err(|_| unreadable())?;
    Ok(Some((
        position.parse().map_err(|_| unreadable())?,
        id.parse().map_err(|_| unreadable())?,
    )))
}

#[cfg(test)]
#[path = "list_program_members_query_handler.tests.rs"]
mod tests;

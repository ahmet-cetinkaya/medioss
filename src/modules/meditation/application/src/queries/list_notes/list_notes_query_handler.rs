use std::sync::Arc;

use chrono::{DateTime, Utc};
use kernel::{Continuation, Page};

use super::list_notes_query::ListNotesQuery;
use super::list_notes_query_validator::ListNotesQueryValidator;
use crate::ports::Note;
use crate::ports::QueryHandler;
use crate::ports::{MeditationRepository, NoteRepository};
use crate::services::load_meditation;
use crate::ApplicationError;

pub struct ListNotesQueryHandler {
    meditations: Arc<dyn MeditationRepository>,
    notes: Arc<dyn NoteRepository>,
    validator: ListNotesQueryValidator,
}

impl ListNotesQueryHandler {
    pub fn new(meditations: Arc<dyn MeditationRepository>, notes: Arc<dyn NoteRepository>) -> Self {
        Self {
            meditations,
            notes,
            validator: ListNotesQueryValidator,
        }
    }
}

#[async_trait::async_trait]
impl QueryHandler<ListNotesQuery> for ListNotesQueryHandler {
    type Output = Page<Note>;

    async fn handle(&self, query: ListNotesQuery) -> Result<Self::Output, ApplicationError> {
        self.validator.validate(&query)?;
        // Newest first (spec FR-035).
        let ListNotesQuery {
            user_id,
            meditation_id,
            after,
            limit,
        } = query;
        load_meditation(self.meditations.as_ref(), meditation_id).await?;
        let remaining = self
            .notes
            .list_for(
                user_id,
                meditation_id,
                note_key(after.as_ref())?,
                limit.get() + 1,
            )
            .await
            .map_err(ApplicationError::Repository)?;
        Ok(Page::take(remaining, limit, |note| {
            Continuation::new([note.created_at.to_rfc3339(), note.id.to_string()])
        }))
    }
}

fn note_key(
    after: Option<&Continuation>,
) -> Result<Option<(DateTime<Utc>, i64)>, ApplicationError> {
    let Some(continuation) = after else {
        return Ok(None);
    };
    let unreadable = || ApplicationError::InvalidInput("unreadable list continuation");
    let [created_at, id] = continuation.fields().map_err(|_| unreadable())?;
    let created_at = DateTime::parse_from_rfc3339(created_at).map_err(|_| unreadable())?;
    Ok(Some((
        created_at.with_timezone(&Utc),
        id.parse().map_err(|_| unreadable())?,
    )))
}

#[cfg(test)]
#[path = "list_notes_query_handler.tests.rs"]
mod tests;

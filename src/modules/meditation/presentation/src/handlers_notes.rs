//! Note handlers: create, list, edit, delete — author-scoped throughout
//! (spec FR-034..037).
use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use kernel::PageLimit;
use meditation_application::commands::create_note::CreateNoteCommand;
use meditation_application::commands::delete_note::DeleteNoteCommand;
use meditation_application::commands::update_note::UpdateNoteCommand;
use meditation_application::queries::list_notes::ListNotesQuery;
use serde::{Deserialize, Serialize};

use crate::page_request::{page_limit, ListContinuation, ListParameters, PageResponse};
use crate::{ensure_browser_origin, ApiError, CurrentActor, SharedDependencies};

#[derive(Deserialize)]
pub struct NoteRequest {
    pub text: String,
}

#[derive(Serialize)]
pub struct NoteResponse {
    pub id: i64,
    pub text: String,
    pub created_at: String,
    pub updated_at: String,
}

fn note_response(note: &meditation_application::ports::Note) -> NoteResponse {
    NoteResponse {
        id: note.id,
        text: note.text.clone(),
        created_at: note.created_at.to_rfc3339(),
        updated_at: note.updated_at.to_rfc3339(),
    }
}

/// `GET /meditation/{id}/notes` — the caller's own notes, newest first
/// (spec FR-035), one batch at a time.
pub async fn notes(
    CurrentActor(actor): CurrentActor,
    State(deps): State<SharedDependencies>,
    Path(id): Path<i64>,
    ListContinuation(after): ListContinuation,
    Query(parameters): Query<ListParameters>,
) -> Result<Json<PageResponse<NoteResponse>>, ApiError> {
    let listed = deps
        .list_notes
        .handle(ListNotesQuery {
            user_id: actor.user_id(),
            meditation_id: id,
            after,
            limit: page_limit(parameters.limit, PageLimit::DEFAULT)?,
        })
        .await
        .map_err(ApiError::Application)?;
    Ok(Json(PageResponse::new(listed, |note| note_response(&note))))
}

/// `POST /meditation/{id}/notes` — create (spec FR-034).
pub async fn create_note(
    CurrentActor(actor): CurrentActor,
    State(deps): State<SharedDependencies>,
    Path(id): Path<i64>,
    headers: HeaderMap,
    Json(request): Json<NoteRequest>,
) -> Result<(StatusCode, Json<NoteResponse>), ApiError> {
    ensure_browser_origin(&headers, &deps.medioss_origin)?;
    let note = deps
        .create_note
        .handle(CreateNoteCommand {
            user_id: actor.user_id(),
            meditation_id: id,
            text: request.text,
        })
        .await
        .map_err(ApiError::Application)?;
    Ok((StatusCode::CREATED, Json(note_response(&note))))
}

/// `PUT /meditation/{id}/notes/{note_id}` — edit the author's note; another
/// author's id is indistinguishable from unknown (spec FR-036/037).
pub async fn update_note(
    CurrentActor(actor): CurrentActor,
    State(deps): State<SharedDependencies>,
    Path((id, note_id)): Path<(i64, i64)>,
    headers: HeaderMap,
    Json(request): Json<NoteRequest>,
) -> Result<StatusCode, ApiError> {
    ensure_browser_origin(&headers, &deps.medioss_origin)?;
    deps.update_note
        .handle(UpdateNoteCommand {
            note_id,
            meditation_id: id,
            user_id: actor.user_id(),
            text: request.text,
        })
        .await
        .map_err(ApiError::Application)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `DELETE /meditation/{id}/notes/{note_id}` — delete the author's note.
pub async fn delete_note(
    CurrentActor(actor): CurrentActor,
    State(deps): State<SharedDependencies>,
    Path((id, note_id)): Path<(i64, i64)>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    ensure_browser_origin(&headers, &deps.medioss_origin)?;
    deps.delete_note
        .handle(DeleteNoteCommand {
            note_id,
            meditation_id: id,
            user_id: actor.user_id(),
        })
        .await
        .map_err(ApiError::Application)?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
#[path = "handlers_notes.tests.rs"]
mod tests;

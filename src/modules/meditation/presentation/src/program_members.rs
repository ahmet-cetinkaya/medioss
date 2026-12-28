//! Program membership handlers (spec FR-027): list, add, move, remove.
use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use kernel::PageLimit;
use meditation_application::commands::add_member::AddMemberCommand;
use meditation_application::commands::move_member::MoveMemberCommand;
use meditation_application::commands::remove_member::RemoveMemberCommand;
use meditation_application::ports::{MemberMove, MoveDirection};
use meditation_application::queries::get_meditation::GetMeditationQuery;
use meditation_application::queries::list_program_members::ListProgramMembersQuery;
use serde::Deserialize;

use crate::meditation_response::{
    caller_favorite_ids, with_playback, MeditationResponse, TagLabel,
};
use crate::page_request::{
    page_limit, CountedPageResponse, ListContinuation, ListParameters, PageResponse,
};
use crate::{ensure_browser_origin, AdminActor, ApiError, CurrentActor, SharedDependencies};

/// `GET /meditation/programs/{id}/members` — the program's meditations, in
/// program order, each with the caller's own progress and its tags; one batch
/// with the number of all members.
pub async fn program_members(
    CurrentActor(actor): CurrentActor,
    State(deps): State<SharedDependencies>,
    Path(id): Path<i64>,
    ListContinuation(after): ListContinuation,
    Query(parameters): Query<ListParameters>,
) -> Result<Json<CountedPageResponse<MeditationResponse>>, ApiError> {
    let listed = deps
        .list_program_members
        .handle(ListProgramMembersQuery {
            program_id: id,
            after,
            limit: page_limit(parameters.limit, PageLimit::DEFAULT)?,
        })
        .await
        .map_err(ApiError::Application)?;
    let favorite_ids = caller_favorite_ids(&deps, actor.user_id()).await;
    let mut responses = Vec::with_capacity(listed.page.items.len());
    for member in &listed.page.items {
        let meditation = deps
            .get_meditation
            .handle(GetMeditationQuery {
                meditation_id: member.membership.meditation_id,
            })
            .await
            .map_err(ApiError::Application)?;
        let mut response = with_playback(
            deps.get_playback_state.as_ref(),
            actor.user_id(),
            &favorite_ids,
            &meditation,
        )
        .await;
        response.tags = Some(
            member
                .tags
                .iter()
                .map(|tag| TagLabel {
                    id: tag.id,
                    name: tag.name.clone(),
                })
                .collect(),
        );
        responses.push(response);
    }
    Ok(Json(CountedPageResponse {
        page: PageResponse {
            items: responses,
            next: listed.page.next.map(|next| next.encode()),
        },
        total: listed.total,
    }))
}

#[derive(Deserialize)]
pub struct MemberRequest {
    pub meditation_id: i64,
}

/// `POST /meditation/programs/{id}/members` — admin add (spec FR-027).
pub async fn add_member(
    AdminActor(_actor): AdminActor,
    State(deps): State<SharedDependencies>,
    Path(id): Path<i64>,
    headers: HeaderMap,
    Json(request): Json<MemberRequest>,
) -> Result<StatusCode, ApiError> {
    ensure_browser_origin(&headers, &deps.medioss_origin)?;
    deps.add_member
        .handle(AddMemberCommand {
            program_id: id,
            meditation_id: request.meditation_id,
        })
        .await
        .map_err(ApiError::Application)?;
    Ok(StatusCode::CREATED)
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DirectionRequest {
    Up,
    Down,
}

#[derive(Deserialize)]
pub struct MoveRequest {
    pub direction: DirectionRequest,
    /// The neighbor the admin saw; `null` when it was not loaded.
    pub neighbor_id: Option<i64>,
}

/// `POST /meditation/programs/{id}/members/{meditation_id}/move` — admin:
/// one place up or down (spec 0017, FR-028). `409` changes nothing.
pub async fn move_member(
    AdminActor(_actor): AdminActor,
    State(deps): State<SharedDependencies>,
    Path((id, meditation_id)): Path<(i64, i64)>,
    headers: HeaderMap,
    Json(request): Json<MoveRequest>,
) -> Result<StatusCode, ApiError> {
    ensure_browser_origin(&headers, &deps.medioss_origin)?;
    deps.move_member
        .handle(MoveMemberCommand {
            program_id: id,
            step: MemberMove {
                meditation_id,
                direction: match request.direction {
                    DirectionRequest::Up => MoveDirection::Up,
                    DirectionRequest::Down => MoveDirection::Down,
                },
                neighbor_id: request.neighbor_id,
            },
        })
        .await
        .map_err(ApiError::Application)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `DELETE /meditation/programs/{id}/members/{meditation_id}` — admin
/// remove (spec FR-027).
pub async fn remove_member(
    AdminActor(_actor): AdminActor,
    State(deps): State<SharedDependencies>,
    Path((id, meditation_id)): Path<(i64, i64)>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    ensure_browser_origin(&headers, &deps.medioss_origin)?;
    deps.remove_member
        .handle(RemoveMemberCommand {
            program_id: id,
            meditation_id,
        })
        .await
        .map_err(ApiError::Application)?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
#[path = "program_members.tests.rs"]
mod tests;

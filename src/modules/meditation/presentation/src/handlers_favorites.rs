//! Favorite handlers: favorite, unfavorite, list — caller-scoped throughout.
use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use meditation_application::commands::favorite_meditation::FavoriteMeditationCommand;
use meditation_application::commands::favorite_program::FavoriteProgramCommand;
use meditation_application::commands::unfavorite_meditation::UnfavoriteMeditationCommand;
use meditation_application::commands::unfavorite_program::UnfavoriteProgramCommand;
use meditation_application::queries::list_favorite_meditations::ListFavoriteMeditationsQuery;
use meditation_application::queries::list_favorite_programs::ListFavoriteProgramsQuery;

use crate::meditation_response::{meditation_response, MeditationResponse, ProgramLabel};
use crate::page_request::{page_limit, ListContinuation, ListParameters, PageResponse};
use crate::programs::{program_response, progress_for, ProgramResponse};
use crate::{ensure_browser_origin, ApiError, CurrentActor, SharedDependencies};

/// `GET /meditation/favorites` — one batch of the caller's favorite
/// meditations, by name. Every row is `favorite: true` and lists the programs
/// it belongs to in `programs`.
pub async fn favorites(
    CurrentActor(actor): CurrentActor,
    State(deps): State<SharedDependencies>,
    ListContinuation(after): ListContinuation,
    Query(parameters): Query<ListParameters>,
) -> Result<Json<PageResponse<MeditationResponse>>, ApiError> {
    let listed = deps
        .list_favorite_meditations
        .handle(ListFavoriteMeditationsQuery {
            user_id: actor.user_id(),
            limit: page_limit(parameters.limit, kernel::PageLimit::DEFAULT)?,
            after,
        })
        .await
        .map_err(ApiError::Application)?;
    Ok(Json(PageResponse::new(listed, |entry| {
        let mut response = meditation_response(&entry.meditation);
        response.favorite = true;
        response.programs = Some(
            entry
                .programs
                .iter()
                .map(|program| ProgramLabel {
                    id: program.id,
                    title: program.title.clone(),
                })
                .collect(),
        );
        response
    })))
}

/// `PUT /meditation/{id}/favorite` — idempotent; `404` for an unknown meditation.
pub async fn favorite(
    CurrentActor(actor): CurrentActor,
    State(deps): State<SharedDependencies>,
    Path(id): Path<i64>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    ensure_browser_origin(&headers, &deps.medioss_origin)?;
    deps.favorite_meditation
        .handle(FavoriteMeditationCommand {
            user_id: actor.user_id(),
            meditation_id: id,
        })
        .await
        .map_err(ApiError::Application)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `DELETE /meditation/{id}/favorite` — idempotent; `404` for an unknown meditation.
pub async fn unfavorite(
    CurrentActor(actor): CurrentActor,
    State(deps): State<SharedDependencies>,
    Path(id): Path<i64>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    ensure_browser_origin(&headers, &deps.medioss_origin)?;
    deps.unfavorite_meditation
        .handle(UnfavoriteMeditationCommand {
            user_id: actor.user_id(),
            meditation_id: id,
        })
        .await
        .map_err(ApiError::Application)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /meditation/programs/favorites` — one batch of the caller's favorite
/// programs, by title.
pub async fn favorite_programs(
    CurrentActor(actor): CurrentActor,
    State(deps): State<SharedDependencies>,
    ListContinuation(after): ListContinuation,
    Query(parameters): Query<ListParameters>,
) -> Result<Json<PageResponse<ProgramResponse>>, ApiError> {
    let listed = deps
        .list_favorite_programs
        .handle(ListFavoriteProgramsQuery {
            user_id: actor.user_id(),
            limit: page_limit(parameters.limit, kernel::PageLimit::DEFAULT)?,
            after,
        })
        .await
        .map_err(ApiError::Application)?;
    let mut responses = Vec::with_capacity(listed.items.len());
    for program in &listed.items {
        let progress = progress_for(&deps, actor.user_id(), program.id).await;
        responses.push(program_response(program, progress, true));
    }
    Ok(Json(PageResponse {
        items: responses,
        next: listed.next.map(|next| next.encode()),
    }))
}

/// `PUT /meditation/programs/{id}/favorite` — idempotent; `404` for an unknown program.
pub async fn favorite_program(
    CurrentActor(actor): CurrentActor,
    State(deps): State<SharedDependencies>,
    Path(id): Path<i64>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    ensure_browser_origin(&headers, &deps.medioss_origin)?;
    deps.favorite_program
        .handle(FavoriteProgramCommand {
            user_id: actor.user_id(),
            program_id: id,
        })
        .await
        .map_err(ApiError::Application)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `DELETE /meditation/programs/{id}/favorite` — idempotent; `404` for an unknown program.
pub async fn unfavorite_program(
    CurrentActor(actor): CurrentActor,
    State(deps): State<SharedDependencies>,
    Path(id): Path<i64>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    ensure_browser_origin(&headers, &deps.medioss_origin)?;
    deps.unfavorite_program
        .handle(UnfavoriteProgramCommand {
            user_id: actor.user_id(),
            program_id: id,
        })
        .await
        .map_err(ApiError::Application)?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
#[path = "handlers_favorites.tests.rs"]
mod tests;

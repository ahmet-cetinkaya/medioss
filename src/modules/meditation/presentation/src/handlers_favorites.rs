//! Favorite handlers: favorite, unfavorite, list — caller-scoped throughout.
use axum::{
    extract::{Path, State},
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
use crate::programs::{program_response, progress_for, ProgramResponse};
use crate::{ensure_browser_origin, ApiError, CurrentActor, SharedDependencies};

/// `GET /meditation/favorites` — the caller's favorite meditations, most
/// recently favorited first. Every row is `favorite: true` and lists the
/// programs it belongs to in `programs`.
pub async fn favorites(
    CurrentActor(actor): CurrentActor,
    State(deps): State<SharedDependencies>,
) -> Result<Json<Vec<MeditationResponse>>, ApiError> {
    let listed = deps
        .list_favorite_meditations
        .handle(ListFavoriteMeditationsQuery {
            user_id: actor.user_id(),
        })
        .await
        .map_err(ApiError::Application)?;
    let responses = listed
        .iter()
        .map(|entry| {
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
        })
        .collect();
    Ok(Json(responses))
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

/// `GET /meditation/programs/favorites` — the caller's favorite programs, in name order.
pub async fn favorite_programs(
    CurrentActor(actor): CurrentActor,
    State(deps): State<SharedDependencies>,
) -> Result<Json<Vec<ProgramResponse>>, ApiError> {
    let listed = deps
        .list_favorite_programs
        .handle(ListFavoriteProgramsQuery {
            user_id: actor.user_id(),
        })
        .await
        .map_err(ApiError::Application)?;
    let mut responses = Vec::with_capacity(listed.len());
    for program in &listed {
        let progress = progress_for(&deps, actor.user_id(), program.id).await;
        responses.push(program_response(program, progress, true));
    }
    Ok(Json(responses))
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

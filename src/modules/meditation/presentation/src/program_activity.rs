//! Per-caller program surfaces: the continue card and the recent strip.
use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use kernel::PageLimit;
use meditation_application::queries::get_continue_program::GetContinueProgramQuery;
use meditation_application::queries::get_meditation::GetMeditationQuery;
use meditation_application::queries::list_recent_programs::ListRecentProgramsQuery;
use serde::{Deserialize, Serialize};

use crate::page_request::page_limit;
use crate::programs::{
    caller_favorite_program_ids, program_response, progress_for, ProgramResponse,
};
use crate::{ApiError, CurrentActor, SharedDependencies};

#[derive(Serialize)]
pub struct ContinueProgramResponse {
    pub program: ProgramResponse,
    pub meditation_id: i64,
    pub meditation_name: Option<String>,
}

/// `GET /meditation/continue` — the program holding the caller's most
/// recently touched meditation, or `204` when there is none yet.
pub async fn continue_program(
    CurrentActor(actor): CurrentActor,
    State(deps): State<SharedDependencies>,
) -> Result<Response, ApiError> {
    let found = deps
        .get_continue_program
        .handle(GetContinueProgramQuery {
            user_id: actor.user_id(),
        })
        .await
        .map_err(ApiError::Application)?;
    let Some(found) = found else {
        return Ok(StatusCode::NO_CONTENT.into_response());
    };
    let favorite_ids = caller_favorite_program_ids(&deps, actor.user_id()).await;
    let progress = progress_for(&deps, actor.user_id(), found.program.id).await;
    let favorite = favorite_ids.contains(&found.program.id);
    // The card still works with the program title when the name is unreadable.
    let meditation_name = deps
        .get_meditation
        .handle(GetMeditationQuery {
            meditation_id: found.meditation_id,
        })
        .await
        .ok()
        .map(|meditation| meditation.name().to_owned());
    Ok(Json(ContinueProgramResponse {
        program: program_response(&found.program, progress, favorite),
        meditation_id: found.meditation_id,
        meditation_name,
    })
    .into_response())
}

#[derive(Deserialize)]
pub struct RecentProgramsQuery {
    pub limit: Option<usize>,
}

#[derive(Serialize)]
pub struct RecentProgramResponse {
    pub program: ProgramResponse,
    pub last_touched_at: String,
}

/// `GET /meditation/recent-programs?limit=N` — the caller's touched
/// programs, most recently touched first, at most `limit` of them (1..=100,
/// default 50; the home page asks for 5). The one list without a continuation.
pub async fn recent_programs(
    CurrentActor(actor): CurrentActor,
    State(deps): State<SharedDependencies>,
    axum::extract::Query(query): axum::extract::Query<RecentProgramsQuery>,
) -> Result<Json<Vec<RecentProgramResponse>>, ApiError> {
    let listed = deps
        .list_recent_programs
        .handle(ListRecentProgramsQuery {
            user_id: actor.user_id(),
            limit: page_limit(query.limit, PageLimit::DEFAULT)?,
        })
        .await
        .map_err(ApiError::Application)?;
    let favorite_ids = caller_favorite_program_ids(&deps, actor.user_id()).await;
    let mut responses = Vec::with_capacity(listed.len());
    for entry in &listed {
        let progress = progress_for(&deps, actor.user_id(), entry.program.id).await;
        let favorite = favorite_ids.contains(&entry.program.id);
        responses.push(RecentProgramResponse {
            program: program_response(&entry.program, progress, favorite),
            last_touched_at: entry.last_touched_at.to_rfc3339(),
        });
    }
    Ok(Json(responses))
}

#[cfg(test)]
#[path = "program_activity.tests.rs"]
mod tests;

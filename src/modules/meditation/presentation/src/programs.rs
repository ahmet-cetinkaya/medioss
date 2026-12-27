//! Program handlers (spec FR-025..028): list, read, create, update, delete.
//! Management routes are admin-gated; reads are authenticated.
use std::collections::HashSet;

use axum::{
    extract::{Multipart, Path, Query, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use meditation_application::commands;
use meditation_application::commands::create_program::CreateProgramCommand;
use meditation_application::commands::delete_program::DeleteProgramCommand;
use meditation_application::commands::update_program::UpdateProgramCommand;
use meditation_application::queries::get_program_standing::{
    GetProgramStandingQuery, PrimaryAction,
};
use meditation_application::queries::list_program_groups::{
    ListProgramGroupsQuery, ProgramGroup, DEFAULT_ROWS, DEFAULT_ROW_PROGRAMS,
};
use meditation_application::queries::list_programs::{
    CategoryFilter, ListProgramsQuery, ListedProgram, ProgramOrder, ProgramState,
};
use serde::{Deserialize, Serialize};

use crate::categories::CategoryResponse;
use crate::page_request::{page_limit, ListContinuation, PageResponse};
use crate::response::read_field_capped;
use crate::{ensure_browser_origin, AdminActor, ApiError, CurrentActor, SharedDependencies};

// Descriptions stay modest: ten times the name bound.
const DESCRIPTION_TO_NAME_LIMIT_RATIO: usize = 10;
/// The `category` parameter's value for programs without one.
const UNCATEGORIZED_PARAMETER: &str = "none";
/// The `order` parameter's value for category order.
const CATEGORY_ORDER_PARAMETER: &str = "category";

#[derive(Serialize)]
pub struct ProgramResponse {
    pub id: i64,
    pub title: String,
    pub description: Option<String>,
    pub has_cover: bool,
    pub category_id: Option<i64>,
    pub created_at: String,
    /// The requesting user's completed share; every program surface must
    /// show it, so an empty program reports `0.0` rather than omitting it.
    pub progress: f64,
    pub favorite: bool,
}

pub(crate) fn program_response(
    program: &meditation_application::ports::Program,
    progress: f64,
    favorite: bool,
) -> ProgramResponse {
    ProgramResponse {
        id: program.id,
        title: program.title.clone(),
        description: program.description.clone(),
        has_cover: program.cover_storage_key.is_some(),
        category_id: program.category_id,
        created_at: program.created_at.to_rfc3339(),
        progress,
        favorite,
    }
}

pub(crate) async fn caller_favorite_program_ids(
    deps: &SharedDependencies,
    user_id: kernel::UserId,
) -> HashSet<i64> {
    use meditation_application::queries::list_favorite_program_ids::ListFavoriteProgramIdsQuery;
    match deps
        .list_favorite_program_ids
        .handle(ListFavoriteProgramIdsQuery { user_id })
        .await
    {
        Ok(ids) => ids,
        Err(error) => {
            tracing::warn!(%error, "favorite program ids unavailable; serving favorite=false");
            HashSet::new()
        }
    }
}

/// The caller's completed share of a program. Decoration, so a failed read
/// reads as no progress.
pub(crate) async fn progress_for(
    deps: &SharedDependencies,
    user_id: kernel::UserId,
    program_id: i64,
) -> f64 {
    deps.get_program_standing
        .handle(GetProgramStandingQuery {
            user_id,
            program_id,
        })
        .await
        .map_or(0.0, |standing| standing.progress)
}

#[derive(Deserialize)]
pub struct ProgramListParameters {
    limit: Option<usize>,
    state: Option<String>,
    category: Option<String>,
    q: Option<String>,
    order: Option<String>,
    not_containing: Option<i64>,
}

fn bad_request() -> ApiError {
    ApiError::StatusCode(StatusCode::BAD_REQUEST)
}

fn program_state(parameter: Option<&str>) -> Result<Option<ProgramState>, ApiError> {
    match parameter {
        None => Ok(None),
        Some("not-started") => Ok(Some(ProgramState::NotStarted)),
        Some("in-progress") => Ok(Some(ProgramState::InProgress)),
        Some("completed") => Ok(Some(ProgramState::Completed)),
        Some(_) => Err(bad_request()),
    }
}

fn category_filter(parameter: Option<&str>) -> Result<Option<CategoryFilter>, ApiError> {
    match parameter {
        None => Ok(None),
        Some(UNCATEGORIZED_PARAMETER) => Ok(Some(CategoryFilter::Uncategorized)),
        Some(id) => id
            .parse()
            .map(|id| Some(CategoryFilter::Category(id)))
            .map_err(|_| bad_request()),
    }
}

fn program_order(parameter: Option<&str>) -> Result<ProgramOrder, ApiError> {
    match parameter {
        None => Ok(ProgramOrder::Title),
        Some(CATEGORY_ORDER_PARAMETER) => Ok(ProgramOrder::Category),
        Some(_) => Err(bad_request()),
    }
}

/// `GET /meditation/programs` — one batch of programs with the caller's
/// progress.
pub async fn programs(
    CurrentActor(actor): CurrentActor,
    State(deps): State<SharedDependencies>,
    ListContinuation(after): ListContinuation,
    Query(parameters): Query<ProgramListParameters>,
) -> Result<Json<PageResponse<ProgramResponse>>, ApiError> {
    let query = ListProgramsQuery {
        user_id: actor.user_id(),
        limit: page_limit(parameters.limit, kernel::PageLimit::DEFAULT)?,
        after,
        state: program_state(parameters.state.as_deref())?,
        category: category_filter(parameters.category.as_deref())?,
        search: parameters.q,
        order: program_order(parameters.order.as_deref())?,
        not_containing: parameters.not_containing,
    };
    let page = deps
        .list_programs
        .handle(query)
        .await
        .map_err(ApiError::Application)?;
    let favorite_ids = caller_favorite_program_ids(&deps, actor.user_id()).await;
    Ok(Json(PageResponse::new(page, |listed| {
        listed_response(listed, &favorite_ids)
    })))
}

fn listed_response(listed: ListedProgram, favorite_ids: &HashSet<i64>) -> ProgramResponse {
    let favorite = favorite_ids.contains(&listed.program.id);
    program_response(&listed.program, listed.progress, favorite)
}

#[derive(Deserialize)]
pub struct ProgramGroupParameters {
    limit: Option<usize>,
    row_limit: Option<usize>,
    state: Option<String>,
}

#[derive(Serialize)]
pub struct ProgramGroupResponse {
    /// `null` for the programs without a category.
    category: Option<CategoryResponse>,
    programs: PageResponse<ProgramResponse>,
}

fn group_response(group: ProgramGroup, favorite_ids: &HashSet<i64>) -> ProgramGroupResponse {
    ProgramGroupResponse {
        category: group.category.map(|category| CategoryResponse {
            id: category.id,
            name: category.name,
        }),
        programs: PageResponse::new(group.programs, |listed| {
            listed_response(listed, favorite_ids)
        }),
    }
}

/// `GET /meditation/programs/groups` — a batch of category rows, each with
/// its first programs.
pub async fn program_groups(
    CurrentActor(actor): CurrentActor,
    State(deps): State<SharedDependencies>,
    ListContinuation(after): ListContinuation,
    Query(parameters): Query<ProgramGroupParameters>,
) -> Result<Json<PageResponse<ProgramGroupResponse>>, ApiError> {
    let query = ListProgramGroupsQuery {
        user_id: actor.user_id(),
        limit: page_limit(parameters.limit, DEFAULT_ROWS)?,
        row_limit: page_limit(parameters.row_limit, DEFAULT_ROW_PROGRAMS)?,
        after,
        state: program_state(parameters.state.as_deref())?,
    };
    let page = deps
        .list_program_groups
        .handle(query)
        .await
        .map_err(ApiError::Application)?;
    let favorite_ids = caller_favorite_program_ids(&deps, actor.user_id()).await;
    Ok(Json(PageResponse::new(page, |group| {
        group_response(group, &favorite_ids)
    })))
}

/// One program with what its main action does (spec 0017, FR-024).
#[derive(Serialize)]
pub struct ProgramDetailResponse {
    #[serde(flatten)]
    pub program: ProgramResponse,
    pub primary_action: PrimaryActionResponse,
}

#[derive(Serialize)]
pub struct PrimaryActionResponse {
    pub kind: &'static str,
    /// `null` exactly when the kind is `unavailable`.
    pub meditation_id: Option<i64>,
}

impl From<PrimaryAction> for PrimaryActionResponse {
    fn from(action: PrimaryAction) -> Self {
        let (kind, meditation_id) = match action {
            PrimaryAction::Unavailable => ("unavailable", None),
            PrimaryAction::Start(id) => ("start", Some(id)),
            PrimaryAction::Continue(id) => ("continue", Some(id)),
            PrimaryAction::PlayAgain(id) => ("play_again", Some(id)),
        };
        Self {
            kind,
            meditation_id,
        }
    }
}

/// `GET /meditation/programs/{id}` — one program with the caller's progress.
pub async fn program(
    CurrentActor(actor): CurrentActor,
    State(deps): State<SharedDependencies>,
    Path(id): Path<i64>,
) -> Result<Json<ProgramDetailResponse>, ApiError> {
    let favorite_ids = caller_favorite_program_ids(&deps, actor.user_id()).await;
    let found = deps
        .programs
        .find_by_id(id)
        .await
        .map_err(meditation_application::ApplicationError::Repository)
        .map_err(ApiError::Application)?
        .ok_or(ApiError::Application(
            meditation_application::ApplicationError::NotFound,
        ))?;
    // The action is not decoration: a failed read fails the request rather
    // than saying the program has nothing to play.
    let standing = deps
        .get_program_standing
        .handle(GetProgramStandingQuery {
            user_id: actor.user_id(),
            program_id: id,
        })
        .await
        .map_err(ApiError::Application)?;
    let favorite = favorite_ids.contains(&found.id);
    Ok(Json(ProgramDetailResponse {
        program: program_response(&found, standing.progress, favorite),
        primary_action: standing.primary_action.into(),
    }))
}

/// `POST /meditation/programs` — admin multipart create (title,
/// description, optional cover file) (spec FR-025/026).
pub async fn create_program(
    AdminActor(_actor): AdminActor,
    State(deps): State<SharedDependencies>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<ProgramResponse>), ApiError> {
    ensure_browser_origin(&headers, &deps.medioss_origin)?;

    let max_cover = deps.max_cover_bytes;
    let max_text = commands::MAX_NAME_LENGTH * 4;
    let mut title: Option<String> = None;
    let mut description: Option<String> = None;
    let mut cover: Option<Vec<u8>> = None;
    while let Some(mut field) = multipart
        .next_field()
        .await
        .map_err(|_| ApiError::StatusCode(StatusCode::BAD_REQUEST))?
    {
        match field.name() {
            Some("title") => {
                let text = read_field_capped(&mut field, max_text).await?;
                title = Some(String::from_utf8_lossy(&text).into_owned());
            }
            Some("description") => {
                let text =
                    read_field_capped(&mut field, max_text * DESCRIPTION_TO_NAME_LIMIT_RATIO)
                        .await?;
                description = Some(String::from_utf8_lossy(&text).into_owned());
            }
            Some("cover") => {
                cover = Some(read_field_capped(&mut field, max_cover).await?);
            }
            _ => {
                let _ = field.bytes().await;
            }
        }
    }

    let title = title.ok_or(ApiError::StatusCode(StatusCode::BAD_REQUEST))?;
    let program = deps
        .create_program
        .handle(CreateProgramCommand {
            title,
            description,
            cover_bytes: cover,
        })
        .await
        .map_err(ApiError::Application)?;
    Ok((
        StatusCode::CREATED,
        Json(program_response(&program, 0.0, false)),
    ))
}

#[derive(Deserialize)]
pub struct UpdateProgramRequest {
    pub title: String,
    pub description: Option<String>,
}

/// `PUT /meditation/programs/{id}` — admin update.
pub async fn update_program(
    AdminActor(_actor): AdminActor,
    State(deps): State<SharedDependencies>,
    Path(id): Path<i64>,
    headers: HeaderMap,
    Json(request): Json<UpdateProgramRequest>,
) -> Result<StatusCode, ApiError> {
    ensure_browser_origin(&headers, &deps.medioss_origin)?;
    deps.update_program
        .handle(UpdateProgramCommand {
            program_id: id,
            title: request.title,
            description: request.description,
        })
        .await
        .map_err(ApiError::Application)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `DELETE /meditation/programs/{id}` — admin delete; meditations stay
/// (spec FR-028).
pub async fn delete_program(
    AdminActor(_actor): AdminActor,
    State(deps): State<SharedDependencies>,
    Path(id): Path<i64>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    ensure_browser_origin(&headers, &deps.medioss_origin)?;
    deps.delete_program
        .handle(DeleteProgramCommand { program_id: id })
        .await
        .map_err(ApiError::Application)?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
#[path = "programs.tests.rs"]
mod tests;

//! Category handlers (spec FR-030..032): list, create, rename, delete, and
//! assigning a program's category. Management routes are admin-gated.
use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use meditation_application::commands::create_category::CreateCategoryCommand;
use meditation_application::commands::delete_category::DeleteCategoryCommand;
use meditation_application::commands::rename_category::RenameCategoryCommand;
use meditation_application::commands::set_program_category::SetProgramCategoryCommand;
use meditation_application::queries::list_categories::ListCategoriesQuery;
use serde::{Deserialize, Serialize};

use crate::page_request::{page_limit, ListContinuation, PageResponse};
use crate::{ensure_browser_origin, AdminActor, ApiError, CurrentActor, SharedDependencies};

#[derive(Deserialize)]
pub struct CreateCategoryRequest {
    pub name: String,
}

#[derive(Deserialize)]
pub struct RenameCategoryRequest {
    pub name: String,
}

#[derive(Serialize)]
pub struct CategoryResponse {
    pub id: i64,
    pub name: String,
}

#[derive(Deserialize)]
pub struct CategoryListParameters {
    limit: Option<usize>,
}

#[derive(Serialize)]
pub struct CountedCategoryResponse {
    id: i64,
    name: String,
    program_count: usize,
}

#[derive(Serialize)]
pub struct CategoryListResponse {
    #[serde(flatten)]
    page: PageResponse<CountedCategoryResponse>,
    uncategorized_count: usize,
}

/// `GET /meditation/categories` — one batch of categories with their program
/// counts.
pub async fn categories(
    CurrentActor(_actor): CurrentActor,
    State(deps): State<SharedDependencies>,
    ListContinuation(after): ListContinuation,
    Query(parameters): Query<CategoryListParameters>,
) -> Result<Json<CategoryListResponse>, ApiError> {
    let listed = deps
        .list_categories
        .handle(ListCategoriesQuery {
            limit: page_limit(parameters.limit, kernel::PageLimit::DEFAULT)?,
            after,
        })
        .await
        .map_err(ApiError::Application)?;
    Ok(Json(CategoryListResponse {
        page: PageResponse::new(listed.page, |counted| CountedCategoryResponse {
            id: counted.category.id,
            name: counted.category.name,
            program_count: counted.program_count,
        }),
        uncategorized_count: listed.uncategorized_count,
    }))
}

/// `POST /meditation/categories` — admin create (spec FR-030).
pub async fn create_category(
    AdminActor(_actor): AdminActor,
    State(deps): State<SharedDependencies>,
    headers: HeaderMap,
    Json(request): Json<CreateCategoryRequest>,
) -> Result<(StatusCode, Json<CategoryResponse>), ApiError> {
    ensure_browser_origin(&headers, &deps.medioss_origin)?;
    let category = deps
        .create_category
        .handle(CreateCategoryCommand { name: request.name })
        .await
        .map_err(ApiError::Application)?;
    Ok((
        StatusCode::CREATED,
        Json(CategoryResponse {
            id: category.id,
            name: category.name,
        }),
    ))
}

/// `PUT /meditation/categories/{id}` — admin rename; the name stays unique
/// instance-wide.
pub async fn rename_category(
    AdminActor(_actor): AdminActor,
    State(deps): State<SharedDependencies>,
    Path(id): Path<i64>,
    headers: HeaderMap,
    Json(request): Json<RenameCategoryRequest>,
) -> Result<StatusCode, ApiError> {
    ensure_browser_origin(&headers, &deps.medioss_origin)?;
    deps.rename_category
        .handle(RenameCategoryCommand {
            category_id: id,
            name: request.name,
        })
        .await
        .map_err(ApiError::Application)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `DELETE /meditation/categories/{id}` — admin delete; programs become
/// uncategorized (spec FR-032).
pub async fn delete_category(
    AdminActor(_actor): AdminActor,
    State(deps): State<SharedDependencies>,
    Path(id): Path<i64>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    ensure_browser_origin(&headers, &deps.medioss_origin)?;
    deps.delete_category
        .handle(DeleteCategoryCommand { category_id: id })
        .await
        .map_err(ApiError::Application)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct CategoryAssignmentRequest {
    pub category_id: Option<i64>,
}

/// `PUT /meditation/programs/{id}/category` — admin assign/clear
/// (spec FR-031).
pub async fn assign_category(
    AdminActor(_actor): AdminActor,
    State(deps): State<SharedDependencies>,
    Path(id): Path<i64>,
    headers: HeaderMap,
    Json(request): Json<CategoryAssignmentRequest>,
) -> Result<StatusCode, ApiError> {
    ensure_browser_origin(&headers, &deps.medioss_origin)?;
    deps.set_program_category
        .handle(SetProgramCategoryCommand {
            program_id: id,
            category_id: request.category_id,
        })
        .await
        .map_err(ApiError::Application)?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
#[path = "categories.tests.rs"]
mod tests;

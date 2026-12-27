//! Tag handlers (spec 0014): the admin manages tags and a meditation's tags,
//! members read the tags the Library offers. Management routes are admin-gated.
use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use meditation_application::commands::create_tag::CreateTagCommand;
use meditation_application::commands::delete_tag::DeleteTagCommand;
use meditation_application::commands::rename_tag::RenameTagCommand;
use meditation_application::commands::set_meditation_tags::SetMeditationTagsCommand;
use meditation_application::queries::list_offered_tags::ListOfferedTagsQuery;
use meditation_application::queries::list_tags::ListTagsQuery;
use serde::{Deserialize, Serialize};

use crate::meditation_response::TagLabel;
use crate::page_request::{page_limit, ListContinuation, ListParameters, PageResponse};
use crate::{ensure_browser_origin, AdminActor, ApiError, CurrentActor, SharedDependencies};

#[derive(Deserialize)]
pub struct TagNameRequest {
    pub name: String,
}

#[derive(Deserialize)]
pub struct MeditationTagsRequest {
    pub tag_ids: Vec<i64>,
}

#[derive(Serialize)]
pub struct AdminTagResponse {
    pub id: i64,
    pub name: String,
    pub meditation_count: usize,
}

/// `GET /meditation/tags` — admin list: one batch of every tag, unused ones
/// included.
pub async fn tags(
    AdminActor(_actor): AdminActor,
    State(deps): State<SharedDependencies>,
    ListContinuation(after): ListContinuation,
    Query(parameters): Query<ListParameters>,
) -> Result<Json<PageResponse<AdminTagResponse>>, ApiError> {
    let listed = deps
        .list_tags
        .handle(ListTagsQuery {
            limit: page_limit(parameters.limit, kernel::PageLimit::DEFAULT)?,
            after,
        })
        .await
        .map_err(ApiError::Application)?;
    Ok(Json(PageResponse::new(listed, |tag| AdminTagResponse {
        id: tag.id,
        name: tag.name,
        meditation_count: tag.meditation_count,
    })))
}

/// `GET /meditation/library/tags` — the tags the Library offers a member:
/// only those in use on a meditation the member can list (FR-015).
pub async fn offered_tags(
    CurrentActor(_actor): CurrentActor,
    State(deps): State<SharedDependencies>,
    ListContinuation(after): ListContinuation,
    Query(parameters): Query<ListParameters>,
) -> Result<Json<PageResponse<TagLabel>>, ApiError> {
    let listed = deps
        .list_offered_tags
        .handle(ListOfferedTagsQuery {
            limit: page_limit(parameters.limit, kernel::PageLimit::DEFAULT)?,
            after,
        })
        .await
        .map_err(ApiError::Application)?;
    Ok(Json(PageResponse::new(listed, |tag| TagLabel {
        id: tag.id,
        name: tag.name,
    })))
}

/// `POST /meditation/tags` — admin create (FR-006).
pub async fn create_tag(
    AdminActor(_actor): AdminActor,
    State(deps): State<SharedDependencies>,
    headers: HeaderMap,
    Json(request): Json<TagNameRequest>,
) -> Result<(StatusCode, Json<TagLabel>), ApiError> {
    ensure_browser_origin(&headers, &deps.medioss_origin)?;
    let tag = deps
        .create_tag
        .handle(CreateTagCommand { name: request.name })
        .await
        .map_err(ApiError::Application)?;
    Ok((
        StatusCode::CREATED,
        Json(TagLabel {
            id: tag.id,
            name: tag.name,
        }),
    ))
}

/// `PUT /meditation/tags/{id}` — admin rename (FR-007).
pub async fn rename_tag(
    AdminActor(_actor): AdminActor,
    State(deps): State<SharedDependencies>,
    Path(id): Path<i64>,
    headers: HeaderMap,
    Json(request): Json<TagNameRequest>,
) -> Result<StatusCode, ApiError> {
    ensure_browser_origin(&headers, &deps.medioss_origin)?;
    deps.rename_tag
        .handle(RenameTagCommand {
            tag_id: id,
            name: request.name,
        })
        .await
        .map_err(ApiError::Application)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `DELETE /meditation/tags/{id}` — admin delete (FR-008).
pub async fn delete_tag(
    AdminActor(_actor): AdminActor,
    State(deps): State<SharedDependencies>,
    Path(id): Path<i64>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    ensure_browser_origin(&headers, &deps.medioss_origin)?;
    deps.delete_tag
        .handle(DeleteTagCommand { tag_id: id })
        .await
        .map_err(ApiError::Application)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `PUT /meditation/meditations/{id}/tags` — admin sets exactly the chosen
/// tags of one meditation (FR-010).
pub async fn set_meditation_tags(
    AdminActor(_actor): AdminActor,
    State(deps): State<SharedDependencies>,
    Path(id): Path<i64>,
    headers: HeaderMap,
    Json(request): Json<MeditationTagsRequest>,
) -> Result<StatusCode, ApiError> {
    ensure_browser_origin(&headers, &deps.medioss_origin)?;
    deps.set_meditation_tags
        .handle(SetMeditationTagsCommand {
            meditation_id: id,
            tag_ids: request.tag_ids,
        })
        .await
        .map_err(ApiError::Application)?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
#[path = "tags.tests.rs"]
mod tests;

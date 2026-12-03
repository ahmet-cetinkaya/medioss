use articles_application::commands::create_category::CreateCategoryCommand;
use articles_application::commands::delete_category::DeleteCategoryCommand;
use articles_application::commands::rename_category::RenameCategoryCommand;
use articles_application::queries::list_categories::ListCategoriesQuery;
use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    routing::{get, put},
    Json, Router,
};
use serde::{Deserialize, Serialize};

use crate::extractors::{AdminActor, CurrentActor};
use crate::router::SharedDependencies;
use crate::support::error_mapping::status_for;
use crate::support::origin_guard::origin;

#[derive(Serialize)]
pub(crate) struct CategoryDto {
    id: i64,
    name: String,
    article_count: i64,
}
impl From<articles_application::queries::list_categories::CategoryWithCount> for CategoryDto {
    fn from(value: articles_application::queries::list_categories::CategoryWithCount) -> Self {
        Self {
            id: value.category.id,
            name: value.category.name,
            article_count: value.article_count,
        }
    }
}

#[derive(Deserialize)]
pub(crate) struct Name {
    name: String,
}

pub(crate) fn register(router: Router<SharedDependencies>) -> Router<SharedDependencies> {
    router
        .route(
            "/articles/categories",
            get(list_categories).post(create_category),
        )
        .route(
            "/articles/categories/{id}",
            put(rename_category).delete(delete_category),
        )
}

async fn list_categories(
    CurrentActor(_actor): CurrentActor,
    State(deps): State<SharedDependencies>,
) -> Result<Json<Vec<CategoryDto>>, StatusCode> {
    deps.list_categories
        .handle(ListCategoriesQuery)
        .await
        .map(|items| Json(items.into_iter().map(Into::into).collect()))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

async fn create_category(
    State(deps): State<SharedDependencies>,
    headers: HeaderMap,
    AdminActor(actor): AdminActor,
    Json(input): Json<Name>,
) -> Result<(StatusCode, Json<CategoryDto>), StatusCode> {
    crate::extractors::admin(&actor)?;
    origin(headers, &deps.medioss_origin)?;
    deps.create_category
        .handle(CreateCategoryCommand { name: input.name })
        .await
        .map(|value| {
            (
                StatusCode::CREATED,
                Json(CategoryDto {
                    id: value.id,
                    name: value.name,
                    article_count: 0,
                }),
            )
        })
        .map_err(status_for)
}

async fn rename_category(
    State(deps): State<SharedDependencies>,
    headers: HeaderMap,
    AdminActor(actor): AdminActor,
    Path(id): Path<i64>,
    Json(input): Json<Name>,
) -> Result<Json<CategoryDto>, StatusCode> {
    crate::extractors::admin(&actor)?;
    origin(headers, &deps.medioss_origin)?;
    deps.rename_category
        .handle(RenameCategoryCommand {
            id,
            name: input.name,
        })
        .await
        .map(|value| {
            Json(CategoryDto {
                id: value.id,
                name: value.name,
                article_count: 0,
            })
        })
        .map_err(status_for)
}

async fn delete_category(
    State(deps): State<SharedDependencies>,
    headers: HeaderMap,
    AdminActor(actor): AdminActor,
    Path(id): Path<i64>,
) -> Result<StatusCode, StatusCode> {
    crate::extractors::admin(&actor)?;
    origin(headers, &deps.medioss_origin)?;
    match deps
        .delete_category
        .handle(DeleteCategoryCommand { id })
        .await
    {
        Ok(()) => Ok(StatusCode::NO_CONTENT),
        Err(error) => Err(status_for(error)),
    }
}

#[cfg(test)]
#[path = "categories.tests.rs"]
mod tests;

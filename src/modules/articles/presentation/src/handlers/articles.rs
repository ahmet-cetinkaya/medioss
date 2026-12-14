use articles_application::commands::create_article::CreateArticleCommand;
use articles_application::commands::delete_article::DeleteArticleCommand;
use articles_application::commands::update_article::UpdateArticleCommand;
use articles_application::queries::get_article::GetArticleQuery;
use articles_application::queries::get_daily_article::GetDailyArticleQuery;
use articles_application::queries::list_articles::ListArticlesQuery;
use articles_application::queries::list_favorite_ids::ListFavoriteIdsQuery;
use articles_domain::Article;
use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

use crate::extractors::{AdminActor, CurrentActor};
use crate::router::SharedDependencies;
use crate::support::error_mapping::status_for;
use crate::support::origin_guard::origin;
use kernel::UserId;

#[derive(Serialize)]
pub(crate) struct ArticleDto {
    id: i64,
    title: String,
    description: String,
    category_id: i64,
    cover_media_id: Option<i64>,
    created_at: String,
    updated_at: String,
}
impl From<Article> for ArticleDto {
    fn from(value: Article) -> Self {
        Self {
            id: value.id,
            title: value.title,
            description: value.description,
            category_id: value.category_id,
            cover_media_id: value.cover_media_id,
            created_at: value.created_at.to_rfc3339(),
            updated_at: value.updated_at.to_rfc3339(),
        }
    }
}

/// A list entry: the article, a short plain-text excerpt of its body and
/// whether the caller favorited it.
#[derive(Serialize)]
pub(crate) struct ArticleSummaryDto {
    #[serde(flatten)]
    article: ArticleDto,
    excerpt: String,
    favorite: bool,
}
impl ArticleSummaryDto {
    fn new(value: Article, favorite_ids: &HashSet<i64>) -> Self {
        let excerpt = articles_domain::excerpt(&value.body);
        let favorite = favorite_ids.contains(&value.id);
        Self {
            article: value.into(),
            excerpt,
            favorite,
        }
    }
}

#[derive(Serialize)]
pub(crate) struct MediaDto {
    id: i64,
    kind: String,
    content_type: String,
    byte_size: i64,
}

#[derive(Serialize)]
pub(crate) struct ArticleDetailDto {
    #[serde(flatten)]
    article: ArticleDto,
    body: String,
    media: Vec<MediaDto>,
    broken_media_ids: Vec<i64>,
    favorite: bool,
}

#[derive(Deserialize)]
pub(crate) struct ArticleInput {
    title: String,
    #[serde(default)]
    description: String,
    category_id: i64,
    cover_media_id: Option<i64>,
    body: String,
}

#[derive(Deserialize, Default)]
pub(crate) struct ListFilter {
    category_id: Option<i64>,
    search: Option<String>,
    /// `favorite=true` lists only the caller's favorites.
    #[serde(default)]
    favorite: bool,
}

pub(crate) fn register(router: Router<SharedDependencies>) -> Router<SharedDependencies> {
    router
        .route(
            "/articles/articles",
            get(list_articles).post(create_article),
        )
        .route(
            "/articles/articles/{id}",
            get(get_article).put(update_article).delete(delete_article),
        )
        .route("/articles/daily-article", get(daily_article))
}

/// `GET /articles/daily-article`: today's article as a list entry (with its
/// excerpt and the caller's favorite flag), the same pick for everyone all
/// day (UTC day); `204` when there are no articles.
async fn daily_article(
    CurrentActor(actor): CurrentActor,
    State(deps): State<SharedDependencies>,
) -> Result<Response, StatusCode> {
    let found = deps
        .get_daily_article
        .handle(GetDailyArticleQuery)
        .await
        .map_err(status_for)?;
    Ok(match found {
        Some(article) => {
            let favorite_ids = caller_favorite_ids(&deps, actor.user_id()).await;
            Json(ArticleSummaryDto::new(article, &favorite_ids)).into_response()
        }
        None => StatusCode::NO_CONTENT.into_response(),
    })
}

/// The favorite flag is decoration, so a failed read degrades to "nothing is
/// a favorite" and a warning instead of failing the whole response.
async fn caller_favorite_ids(deps: &SharedDependencies, user_id: UserId) -> HashSet<i64> {
    match deps
        .list_favorite_ids
        .handle(ListFavoriteIdsQuery { user_id })
        .await
    {
        Ok(ids) => ids,
        Err(error) => {
            tracing::warn!(%error, "favorite ids unavailable; serving favorite=false");
            HashSet::new()
        }
    }
}

async fn list_articles(
    CurrentActor(actor): CurrentActor,
    State(deps): State<SharedDependencies>,
    Query(filter): Query<ListFilter>,
) -> Result<Json<Vec<ArticleSummaryDto>>, StatusCode> {
    let user_id = actor.user_id();
    let items = deps
        .list_articles
        .handle(ListArticlesQuery {
            category_id: filter.category_id,
            search: filter.search,
            favorites_of: filter.favorite.then_some(user_id),
        })
        .await
        .map_err(status_for)?;
    let favorite_ids = caller_favorite_ids(&deps, user_id).await;
    Ok(Json(
        items
            .into_iter()
            .map(|article| ArticleSummaryDto::new(article, &favorite_ids))
            .collect(),
    ))
}

async fn get_article(
    CurrentActor(actor): CurrentActor,
    State(deps): State<SharedDependencies>,
    Path(id): Path<i64>,
) -> Result<Json<ArticleDetailDto>, StatusCode> {
    let detail = deps
        .get_article
        .handle(GetArticleQuery { id })
        .await
        .map_err(status_for)?;
    let article = detail.article;
    let favorite = caller_favorite_ids(&deps, actor.user_id())
        .await
        .contains(&article.id);
    Ok(Json(ArticleDetailDto {
        article: article.clone().into(),
        body: article.body,
        media: detail
            .media
            .into_iter()
            .map(|m| MediaDto {
                id: m.id,
                kind: m.kind.as_str().to_owned(),
                content_type: m.content_type,
                byte_size: m.byte_size,
            })
            .collect(),
        broken_media_ids: detail.broken_media_ids,
        favorite,
    }))
}

async fn create_article(
    State(deps): State<SharedDependencies>,
    headers: HeaderMap,
    AdminActor(actor): AdminActor,
    Json(input): Json<ArticleInput>,
) -> Result<(StatusCode, Json<ArticleDto>), StatusCode> {
    crate::extractors::admin(&actor)?;
    origin(headers, &deps.medioss_origin)?;
    deps.create_article
        .handle(CreateArticleCommand {
            title: input.title,
            description: input.description,
            category_id: input.category_id,
            cover_media_id: input.cover_media_id,
            body: input.body,
        })
        .await
        .map(|value| (StatusCode::CREATED, Json(value.into())))
        .map_err(status_for)
}

async fn update_article(
    State(deps): State<SharedDependencies>,
    headers: HeaderMap,
    AdminActor(actor): AdminActor,
    Path(id): Path<i64>,
    Json(input): Json<ArticleInput>,
) -> Result<Json<ArticleDto>, StatusCode> {
    crate::extractors::admin(&actor)?;
    origin(headers, &deps.medioss_origin)?;
    deps.update_article
        .handle(UpdateArticleCommand {
            id,
            title: input.title,
            description: input.description,
            category_id: input.category_id,
            cover_media_id: input.cover_media_id,
            body: input.body,
        })
        .await
        .map(Into::into)
        .map(Json)
        .map_err(status_for)
}

async fn delete_article(
    State(deps): State<SharedDependencies>,
    headers: HeaderMap,
    AdminActor(actor): AdminActor,
    Path(id): Path<i64>,
) -> Result<StatusCode, StatusCode> {
    crate::extractors::admin(&actor)?;
    origin(headers, &deps.medioss_origin)?;
    match deps
        .delete_article
        .handle(DeleteArticleCommand { id })
        .await
    {
        Ok(()) => Ok(StatusCode::NO_CONTENT),
        Err(error) => Err(status_for(error)),
    }
}

#[cfg(test)]
#[path = "articles.tests.rs"]
mod tests;

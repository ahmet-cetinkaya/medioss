//! Favorite handlers for articles: favorite, unfavorite — caller-scoped.
use articles_application::commands::favorite_article::FavoriteArticleCommand;
use articles_application::commands::unfavorite_article::UnfavoriteArticleCommand;
use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};

use crate::extractors::CurrentActor;
use crate::router::SharedDependencies;
use crate::support::error_mapping::status_for;
use crate::support::origin_guard::origin;

pub(crate) fn register(
    router: axum::Router<SharedDependencies>,
) -> axum::Router<SharedDependencies> {
    router.route(
        "/articles/articles/{id}/favorite",
        axum::routing::put(favorite_article).delete(unfavorite_article),
    )
}

async fn favorite_article(
    CurrentActor(actor): CurrentActor,
    State(deps): State<SharedDependencies>,
    Path(id): Path<i64>,
    headers: HeaderMap,
) -> Result<StatusCode, StatusCode> {
    origin(headers, &deps.medioss_origin)?;
    deps.favorite_article
        .handle(FavoriteArticleCommand {
            user_id: actor.user_id(),
            article_id: id,
        })
        .await
        .map(|_| StatusCode::NO_CONTENT)
        .map_err(status_for)
}

async fn unfavorite_article(
    CurrentActor(actor): CurrentActor,
    State(deps): State<SharedDependencies>,
    Path(id): Path<i64>,
    headers: HeaderMap,
) -> Result<StatusCode, StatusCode> {
    origin(headers, &deps.medioss_origin)?;
    deps.unfavorite_article
        .handle(UnfavoriteArticleCommand {
            user_id: actor.user_id(),
            article_id: id,
        })
        .await
        .map(|_| StatusCode::NO_CONTENT)
        .map_err(status_for)
}

#[cfg(test)]
#[path = "favorites.tests.rs"]
mod tests;

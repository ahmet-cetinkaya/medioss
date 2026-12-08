use std::sync::Arc;

use axum::{
    body::Body,
    http::{HeaderName, Request, StatusCode},
    Router,
};
use kernel::{Actor, Role, UserId};
use tower::ServiceExt;

use crate::router::{articles_router, ArticlesDependencies};
use articles_application::test_support::{FakeBlobStore, FakeRepositories};

pub(super) const TEST_MAX_UPLOAD_BYTES: usize = 100 * 1024 * 1024;

pub(super) fn member_actor() -> Actor {
    Actor::new(UserId::new(2), Role::Member)
}

pub(super) fn other_member_actor() -> Actor {
    Actor::new(UserId::new(3), Role::Member)
}

pub(super) fn admin_actor() -> Actor {
    Actor::new(UserId::new(1), Role::Admin)
}

/// Sniffs the `ID3` prefix as MP3 and rejects everything else, so router tests
/// exercise the unknown-magic path.
struct PrefixSniffer;

#[async_trait::async_trait]
impl articles_application::ports::media::MediaSniffer for PrefixSniffer {
    async fn sniff(
        &self,
        bytes: &[u8],
    ) -> Option<articles_application::ports::media::SniffedMedia> {
        bytes
            .starts_with(b"ID3")
            .then_some(articles_application::ports::media::SniffedMedia::Mp3)
    }
}

pub(super) struct TestApp {
    pub(super) router: Router,
}

pub(super) fn app() -> TestApp {
    app_with_cap(TEST_MAX_UPLOAD_BYTES)
}

pub(super) fn app_with_cap(max_upload_bytes: usize) -> TestApp {
    let repos = FakeRepositories::default();
    let blobs = Arc::new(FakeBlobStore::new());
    let staging = Arc::new(articles_application::test_support::FakeUploadStaging::default());
    let deps = ArticlesDependencies {
        list_categories: Arc::new(
            articles_application::queries::list_categories::ListCategoriesQueryHandler::new(
                Arc::new(repos.clone()),
            ),
        ),
        list_articles: Arc::new(
            articles_application::queries::list_articles::ListArticlesQueryHandler::new(
                Arc::new(repos.clone()),
                Arc::new(repos.clone()),
            ),
        ),
        get_daily_article: Arc::new(
            articles_application::queries::get_daily_article::GetDailyArticleQueryHandler::new(
                Arc::new(repos.clone()),
                Arc::new(articles_application::test_support::FixedClock(chrono::Utc::now())),
            ),
        ),
        get_article: Arc::new(
            articles_application::queries::get_article::GetArticleQueryHandler::new(
                Arc::new(repos.clone()),
                Arc::new(repos.clone()),
            ),
        ),
        create_category: Arc::new(
            articles_application::commands::create_category::CreateCategoryCommandHandler::new(
                Arc::new(repos.clone()),
            ),
        ),
        rename_category: Arc::new(
            articles_application::commands::rename_category::RenameCategoryCommandHandler::new(
                Arc::new(repos.clone()),
            ),
        ),
        delete_category: Arc::new(
            articles_application::commands::delete_category::DeleteCategoryCommandHandler::new(
                Arc::new(repos.clone()),
            ),
        ),
        create_article: Arc::new(
            articles_application::commands::create_article::CreateArticleCommandHandler::new(
                Arc::new(repos.clone()),
                Arc::new(repos.clone()),
                Arc::new(repos.clone()),
            ),
        ),
        update_article: Arc::new(
            articles_application::commands::update_article::UpdateArticleCommandHandler::new(
                Arc::new(repos.clone()),
                Arc::new(repos.clone()),
                Arc::new(repos.clone()),
                blobs.clone(),
            ),
        ),
        delete_article: Arc::new(
            articles_application::commands::delete_article::DeleteArticleCommandHandler::new(
                Arc::new(repos.clone()),
                Arc::new(repos.clone()),
                Arc::new(repos.clone()),
                blobs.clone(),
            ),
        ),
        favorite_article: Arc::new(
            articles_application::commands::favorite_article::FavoriteArticleCommandHandler::new(
                Arc::new(repos.clone()),
                Arc::new(repos.clone()),
                Arc::new(articles_application::test_support::FixedClock(chrono::Utc::now())),
            ),
        ),
        unfavorite_article: Arc::new(
            articles_application::commands::unfavorite_article::UnfavoriteArticleCommandHandler::new(
                Arc::new(repos.clone()),
                Arc::new(repos.clone()),
            ),
        ),
        list_favorite_ids: Arc::new(
            articles_application::queries::list_favorite_ids::ListFavoriteIdsQueryHandler::new(
                Arc::new(repos.clone()),
            ),
        ),
        upload_media: Arc::new(
            articles_application::commands::upload_article_media::UploadArticleMediaCommandHandler::new(
                staging.clone(),
                Arc::new(PrefixSniffer),
                Arc::new(articles_application::test_support::FakeImageNormalizer),
                blobs.clone(),
                Arc::new(repos.clone()),
            ),
        ),
        delete_orphan_media: Arc::new(
            articles_application::commands::delete_orphan_media::DeleteOrphanMediaCommandHandler::new(
                Arc::new(repos.clone()),
                blobs.clone(),
            ),
        ),
        sweep_abandoned_media: Arc::new(
            articles_application::commands::sweep_abandoned_media::SweepAbandonedMediaCommandHandler::new(
                Arc::new(repos.clone()),
                blobs.clone(),
            ),
        ),
        store: blobs.clone(),
        media: Arc::new(repos.clone()),
        medioss_origin: Arc::new("http://localhost".to_owned()),
        staging,
        max_upload_bytes,
    };
    TestApp {
        router: articles_router(max_upload_bytes).with_state(Arc::new(deps)),
    }
}

pub(super) async fn call(
    app: &TestApp,
    actor: Option<Actor>,
    method: &str,
    path: &str,
    headers: Vec<(&str, &str)>,
    body: Body,
) -> (StatusCode, Vec<(HeaderName, String)>, Vec<u8>) {
    let mut request = Request::builder().method(method).uri(path);
    for (name, value) in headers {
        request = request.header(name, value);
    }
    request = request.header("origin", "http://localhost");
    let mut request = request.body(body).unwrap();
    if let Some(actor) = actor {
        request.extensions_mut().insert(actor);
    }
    let response = app.router.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response
        .headers()
        .iter()
        .map(|(name, value)| (name.clone(), value.to_str().unwrap_or("").to_owned()))
        .collect();
    let body = axum::body::to_bytes(response.into_body(), 128 * 1024 * 1024)
        .await
        .unwrap()
        .to_vec();
    (status, headers, body)
}

pub(super) fn json(payload: &str) -> (Vec<(&'static str, &'static str)>, Body) {
    (
        vec![("content-type", "application/json")],
        Body::from(payload.to_owned()),
    )
}

/// A multipart body carrying `kind` and one `file` field.
pub(super) fn media_form(kind: &str, bytes: &[u8]) -> (Vec<(&'static str, &'static str)>, Body) {
    let mut body = b"--XB\r\nContent-Disposition: form-data; name=\"kind\"\r\n\r\n".to_vec();
    body.extend_from_slice(kind.as_bytes());
    body.extend_from_slice(
        b"\r\n--XB\r\nContent-Disposition: form-data; name=\"file\"; filename=\"f\"\r\n\r\n",
    );
    body.extend_from_slice(bytes);
    body.extend_from_slice(b"\r\n--XB--\r\n");
    // Real clients declare the length, which lets the body-limit layer answer 413 up front.
    let content_length: &'static str = Box::leak(body.len().to_string().into_boxed_str());
    (
        vec![
            ("content-type", "multipart/form-data; boundary=XB"),
            ("content-length", content_length),
        ],
        Body::from(body),
    )
}

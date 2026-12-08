use sea_orm::DatabaseConnection;
use std::sync::Arc;

use articles_infrastructure::media::{MediaStoreBlobs, TempFileStaging};
use articles_presentation::{ArticlesDependencies, SharedDependencies};

/// 2000 px, not the planned 2048: the shared normalizer rejects canvases over
/// 4 megapixels, and 2048 x 2048 exceeds that.
const MAX_BODY_IMAGE_DIMENSION: u32 = 2000;
const MAX_BODY_IMAGE_OUTPUT_BYTES: usize = 5 * 1024 * 1024;
/// Abandoned uploads older than this are swept at startup.
pub const ABANDONED_MEDIA_TTL: chrono::Duration = chrono::Duration::hours(24);

/// One normalizer over the shared image pipeline per spec (body vs cover).
pub struct ArticleImageNormalizer {
    maximum_dimension: u32,
    maximum_output_bytes: usize,
}

#[async_trait::async_trait]
impl articles_application::ports::media::ImageNormalizer for ArticleImageNormalizer {
    async fn normalize(
        &self,
        bytes: Vec<u8>,
    ) -> Result<Vec<u8>, articles_application::ports::media::ImageNormalizationError> {
        crate::image_normalization::normalize(
            bytes,
            crate::image_normalization::ImageSpec {
                maximum_dimension: self.maximum_dimension,
                maximum_output_bytes: self.maximum_output_bytes,
                square: false,
            },
        )
        .await
        .map_err(|e| match e {
            crate::image_normalization::ImageNormalizationError::InvalidPayload => {
                articles_application::ports::media::ImageNormalizationError::InvalidPayload
            }
            crate::image_normalization::ImageNormalizationError::OutputTooLarge => {
                articles_application::ports::media::ImageNormalizationError::OutputTooLarge
            }
            crate::image_normalization::ImageNormalizationError::WorkerFailed => {
                articles_application::ports::media::ImageNormalizationError::WorkerFailed
            }
            crate::image_normalization::ImageNormalizationError::Busy => {
                articles_application::ports::media::ImageNormalizationError::Busy
            }
        })
    }
}

/// Builds the articles module and also returns its favorites repository, which
/// the cross-module user deletion needs to purge a deleted user's favorites.
pub fn articles_dependencies(
    db: DatabaseConnection,
    data_dir: &std::path::Path,
    medioss_origin: Arc<String>,
    max_upload_bytes: usize,
) -> (
    SharedDependencies,
    Arc<dyn articles_application::ports::ArticleFavoriteRepository>,
) {
    use articles_application::commands::create_article::CreateArticleCommandHandler;
    use articles_application::commands::create_category::CreateCategoryCommandHandler;
    use articles_application::commands::delete_article::DeleteArticleCommandHandler;
    use articles_application::commands::delete_category::DeleteCategoryCommandHandler;
    use articles_application::commands::delete_orphan_media::DeleteOrphanMediaCommandHandler;
    use articles_application::commands::favorite_article::FavoriteArticleCommandHandler;
    use articles_application::commands::rename_category::RenameCategoryCommandHandler;
    use articles_application::commands::sweep_abandoned_media::SweepAbandonedMediaCommandHandler;
    use articles_application::commands::unfavorite_article::UnfavoriteArticleCommandHandler;
    use articles_application::commands::update_article::UpdateArticleCommandHandler;
    use articles_application::commands::upload_article_media::UploadArticleMediaCommandHandler;
    use articles_application::queries::get_article::GetArticleQueryHandler;
    use articles_application::queries::get_daily_article::GetDailyArticleQueryHandler;
    use articles_application::queries::list_articles::ListArticlesQueryHandler;
    use articles_application::queries::list_categories::ListCategoriesQueryHandler;
    use articles_application::queries::list_favorite_ids::ListFavoriteIdsQueryHandler;
    use articles_infrastructure::clock::SystemClock;
    use articles_infrastructure::media::sniffing::MagicSniffer;
    use articles_infrastructure::persistence::{
        SeaOrmArticleFavoriteRepository, SeaOrmArticleRepository, SeaOrmCategoryRepository,
        SeaOrmMediaRepository,
    };

    let categories: Arc<dyn articles_application::ports::CategoryRepository> =
        Arc::new(SeaOrmCategoryRepository::new(db.clone()));
    let articles: Arc<dyn articles_application::ports::ArticleRepository> =
        Arc::new(SeaOrmArticleRepository::new(db.clone()));
    let favorites: Arc<dyn articles_application::ports::ArticleFavoriteRepository> =
        Arc::new(SeaOrmArticleFavoriteRepository::new(db.clone()));
    let media: Arc<dyn articles_application::ports::MediaRepository> =
        Arc::new(SeaOrmMediaRepository::new(db.clone()));
    let staging_root = data_dir.join(crate::bootstrap::scratch_dir::SCRATCH_DIR_NAME);
    let staging: Arc<dyn articles_application::ports::staged_upload::UploadStaging> =
        Arc::new(TempFileStaging::new(staging_root.clone()));
    let store: Arc<dyn articles_application::ports::media::BlobStore> =
        Arc::new(MediaStoreBlobs::new(
            media_store::MediaStore::new(data_dir.join("media")),
            staging_root.clone(),
        ));
    let normalizer: Arc<dyn articles_application::ports::media::ImageNormalizer> =
        Arc::new(ArticleImageNormalizer {
            maximum_dimension: MAX_BODY_IMAGE_DIMENSION,
            maximum_output_bytes: MAX_BODY_IMAGE_OUTPUT_BYTES,
        });

    let dependencies = Arc::new(ArticlesDependencies {
        list_categories: Arc::new(ListCategoriesQueryHandler::new(categories.clone())),
        list_articles: Arc::new(ListArticlesQueryHandler::new(
            articles.clone(),
            favorites.clone(),
        )),
        get_daily_article: Arc::new(GetDailyArticleQueryHandler::new(
            articles.clone(),
            Arc::new(SystemClock),
        )),
        get_article: Arc::new(GetArticleQueryHandler::new(articles.clone(), media.clone())),
        create_category: Arc::new(CreateCategoryCommandHandler::new(categories.clone())),
        rename_category: Arc::new(RenameCategoryCommandHandler::new(categories.clone())),
        delete_category: Arc::new(DeleteCategoryCommandHandler::new(categories.clone())),
        create_article: Arc::new(CreateArticleCommandHandler::new(
            articles.clone(),
            categories.clone(),
            media.clone(),
        )),
        update_article: Arc::new(UpdateArticleCommandHandler::new(
            articles.clone(),
            categories.clone(),
            media.clone(),
            store.clone(),
        )),
        delete_article: Arc::new(DeleteArticleCommandHandler::new(
            articles.clone(),
            media.clone(),
            favorites.clone(),
            store.clone(),
        )),
        favorite_article: Arc::new(FavoriteArticleCommandHandler::new(
            articles.clone(),
            favorites.clone(),
            Arc::new(SystemClock),
        )),
        unfavorite_article: Arc::new(UnfavoriteArticleCommandHandler::new(
            articles.clone(),
            favorites.clone(),
        )),
        list_favorite_ids: Arc::new(ListFavoriteIdsQueryHandler::new(favorites.clone())),
        upload_media: Arc::new(UploadArticleMediaCommandHandler::new(
            staging.clone(),
            Arc::new(MagicSniffer),
            normalizer.clone(),
            store.clone(),
            media.clone(),
        )),
        delete_orphan_media: Arc::new(DeleteOrphanMediaCommandHandler::new(
            media.clone(),
            store.clone(),
        )),
        sweep_abandoned_media: Arc::new(SweepAbandonedMediaCommandHandler::new(
            media.clone(),
            store.clone(),
        )),
        store: store.clone(),
        media: media.clone(),
        medioss_origin,
        staging,
        max_upload_bytes,
    });
    (dependencies, favorites)
}

/// How often abandoned uploads are looked for while the server runs.
const MEDIA_SWEEP_INTERVAL: std::time::Duration = std::time::Duration::from_secs(60 * 60);

/// Runs the sweep now and then every [`MEDIA_SWEEP_INTERVAL`], so abandoned
/// uploads do not wait for a restart.
pub fn spawn_media_sweeper(deps: SharedDependencies) {
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(MEDIA_SWEEP_INTERVAL);
        loop {
            ticker.tick().await;
            sweep_abandoned_media(&deps).await;
        }
    });
}

/// Deletes unclaimed uploads older than the TTL (abandoned editors).
pub async fn sweep_abandoned_media(deps: &SharedDependencies) {
    use articles_application::commands::sweep_abandoned_media::SweepAbandonedMediaCommand;
    let before = chrono::Utc::now() - ABANDONED_MEDIA_TTL;
    match deps
        .sweep_abandoned_media
        .handle(SweepAbandonedMediaCommand { before })
        .await
    {
        Ok(swept) if swept > 0 => tracing::info!("swept {swept} abandoned article uploads"),
        Ok(_) => {}
        Err(error) => tracing::warn!("article media sweep failed: {error}"),
    }
}

#[cfg(test)]
#[path = "articles.tests.rs"]
mod tests;

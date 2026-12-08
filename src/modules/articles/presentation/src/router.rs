use articles_application::commands::create_article::CreateArticleCommand;
use articles_application::commands::create_category::CreateCategoryCommand;
use articles_application::commands::delete_article::DeleteArticleCommand;
use articles_application::commands::delete_category::DeleteCategoryCommand;
use articles_application::commands::delete_orphan_media::DeleteOrphanMediaCommand;
use articles_application::commands::rename_category::RenameCategoryCommand;
use articles_application::commands::sweep_abandoned_media::SweepAbandonedMediaCommand;
use articles_application::commands::update_article::UpdateArticleCommand;
use articles_application::commands::upload_article_media::UploadArticleMediaCommand;
use articles_application::ports::staged_upload::UploadStaging;
use articles_application::ports::{CommandHandler, MediaRepository, QueryHandler};
use articles_application::queries::get_article::GetArticleQuery;
use articles_application::queries::get_daily_article::GetDailyArticleQuery;
use articles_application::queries::list_articles::ListArticlesQuery;
use articles_application::queries::list_categories::ListCategoriesQuery;
use articles_domain::{Article, ArticleCategory, ArticleMedia};
use std::sync::Arc;

use articles_application::ports::media::BlobStore;
use axum::Router;

/// Everything the articles routes need, resolved at the composition root.
#[derive(Clone)]
pub struct ArticlesDependencies {
    pub list_categories: Arc<
        dyn QueryHandler<
            ListCategoriesQuery,
            Output = Vec<articles_application::queries::list_categories::CategoryWithCount>,
        >,
    >,
    pub list_articles: Arc<dyn QueryHandler<ListArticlesQuery, Output = Vec<Article>>>,
    pub get_daily_article: Arc<dyn QueryHandler<GetDailyArticleQuery, Output = Option<Article>>>,
    pub get_article: Arc<
        dyn QueryHandler<
            GetArticleQuery,
            Output = articles_application::queries::get_article::ArticleDetail,
        >,
    >,
    pub create_category: Arc<dyn CommandHandler<CreateCategoryCommand, Output = ArticleCategory>>,
    pub rename_category: Arc<dyn CommandHandler<RenameCategoryCommand, Output = ArticleCategory>>,
    pub delete_category: Arc<dyn CommandHandler<DeleteCategoryCommand, Output = ()>>,
    pub create_article: Arc<dyn CommandHandler<CreateArticleCommand, Output = Article>>,
    pub update_article: Arc<dyn CommandHandler<UpdateArticleCommand, Output = Article>>,
    pub delete_article: Arc<dyn CommandHandler<DeleteArticleCommand, Output = ()>>,
    pub upload_media: Arc<dyn CommandHandler<UploadArticleMediaCommand, Output = ArticleMedia>>,
    pub delete_orphan_media: Arc<dyn CommandHandler<DeleteOrphanMediaCommand, Output = ()>>,
    pub sweep_abandoned_media: Arc<dyn CommandHandler<SweepAbandonedMediaCommand, Output = usize>>,
    pub store: Arc<dyn BlobStore>,
    pub media: Arc<dyn MediaRepository>,
    pub medioss_origin: Arc<String>,
    /// Disk staging the media upload's file field streams into.
    pub staging: Arc<dyn UploadStaging>,
    /// Cap on a media upload's file field; `articles_router` must receive
    /// the same value.
    pub max_upload_bytes: usize,
}
pub type SharedDependencies = Arc<ArticlesDependencies>;

pub fn articles_router(max_upload_bytes: usize) -> Router<SharedDependencies> {
    let router = Router::new();
    let router = crate::handlers::categories::register(router);
    let router = crate::handlers::articles::register(router);
    crate::handlers::media::register(router, max_upload_bytes)
}

#[cfg(test)]
#[path = "router.tests.rs"]
mod tests;

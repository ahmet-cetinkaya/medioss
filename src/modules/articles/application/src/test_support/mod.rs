//! In-memory fakes for application-layer tests and router tests.

mod fake_article_favorite_repository;
mod fake_blob_store;
mod fake_media_ports;
mod fake_upload_staging;
mod fixed_clock;
mod user_ids;

pub use fake_blob_store::FakeBlobStore;
pub use fake_media_ports::{FakeImageNormalizer, FakeSniffer};
pub use fake_upload_staging::FakeUploadStaging;
pub use fixed_clock::FixedClock;
pub use user_ids::{user_a, user_b};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use std::sync::{Arc, Mutex};

use crate::ports::{
    ArticleMediaRecord, ArticleRecord, ArticleRepository, ArticleSave, CategoryDelete,
    CategoryRepository, ClaimObjection, MediaClaim, MediaRepository,
};
use articles_domain::{Article, ArticleCategory, ArticleMedia};
use kernel::UserId;

/// One favorite: user, article, and when it was favorited.
pub type FavoriteRow = (UserId, i64, DateTime<Utc>);

#[derive(Default)]
pub struct RepositoryState {
    pub categories: Vec<ArticleCategory>,
    pub articles: Vec<Article>,
    pub media: Vec<ArticleMedia>,
    pub next_category_id: i64,
    pub next_article_id: i64,
    pub next_media_id: i64,
}

impl RepositoryState {
    fn next_id(slot: &mut i64) -> i64 {
        *slot = (*slot).max(0) + 1;
        *slot
    }
}

/// Cloneable handle to in-memory repositories: cloning shares the state
/// through an `Arc`, so one owner creates the state and clones wire into
/// handlers (the same object model the real repositories use).
#[derive(Clone, Default)]
pub struct FakeRepositories {
    pub state: Arc<Mutex<RepositoryState>>,
    /// Makes `MediaRepository::create` fail, to test cleanup after a stored blob.
    pub fail_media_create: Arc<std::sync::atomic::AtomicBool>,
    /// `(user, article, favorited at)`: one row per favorite.
    pub favorites: Arc<Mutex<Vec<FavoriteRow>>>,
}

impl FakeRepositories {
    pub fn with_state(state: RepositoryState) -> Self {
        Self {
            state: Arc::new(Mutex::new(state)),
            fail_media_create: Default::default(),
            favorites: Default::default(),
        }
    }
}

pub type FakeCategoryRepository = FakeRepositories;
pub type FakeArticleRepository = FakeRepositories;
pub type FakeMediaRepository = FakeRepositories;

impl FakeRepositories {
    pub fn with_category(name: &str) -> Self {
        let repo = Self::default();
        repo.state
            .lock()
            .unwrap()
            .categories
            .push(ArticleCategory::new(1, name).unwrap());
        repo.state.lock().unwrap().next_category_id = 1;
        repo
    }
}

#[async_trait]
impl CategoryRepository for FakeRepositories {
    async fn name_taken(&self, name: &str) -> Result<bool, String> {
        Ok(self
            .state
            .lock()
            .unwrap()
            .categories
            .iter()
            .any(|c| c.name.eq_ignore_ascii_case(name.trim())))
    }

    async fn list(&self) -> Result<Vec<ArticleCategory>, String> {
        Ok(self.state.lock().unwrap().categories.clone())
    }

    async fn find(&self, id: i64) -> Result<Option<ArticleCategory>, String> {
        Ok(self
            .state
            .lock()
            .unwrap()
            .categories
            .iter()
            .find(|c| c.id == id)
            .cloned())
    }

    async fn create(&self, name: &str) -> Result<ArticleCategory, String> {
        let mut state = self.state.lock().unwrap();
        if state
            .categories
            .iter()
            .any(|c| c.name.eq_ignore_ascii_case(name.trim()))
        {
            return Err("duplicate category name".to_string());
        }
        let id = RepositoryState::next_id(&mut state.next_category_id);
        let category = ArticleCategory::new(id, name).map_err(|e| e.to_string())?;
        state.categories.push(category.clone());
        Ok(category)
    }

    async fn rename(&self, id: i64, name: &str) -> Result<Option<ArticleCategory>, String> {
        let mut state = self.state.lock().unwrap();
        if state
            .categories
            .iter()
            .any(|c| c.id != id && c.name.eq_ignore_ascii_case(name.trim()))
        {
            return Err("duplicate category name".to_string());
        }
        let Some(category) = state.categories.iter_mut().find(|c| c.id == id) else {
            return Ok(None);
        };
        category.name = name.trim().to_owned();
        Ok(Some(category.clone()))
    }

    async fn article_count(&self, id: i64) -> Result<i64, String> {
        Ok(self
            .state
            .lock()
            .unwrap()
            .articles
            .iter()
            .filter(|a| a.category_id == id)
            .count() as i64)
    }

    async fn delete(&self, id: i64) -> Result<CategoryDelete, String> {
        let mut state = self.state.lock().unwrap();
        if !state.categories.iter().any(|c| c.id == id) {
            return Ok(CategoryDelete::NotFound);
        }
        if state.articles.iter().any(|a| a.category_id == id) {
            return Ok(CategoryDelete::InUse);
        }
        state.categories.retain(|c| c.id != id);
        Ok(CategoryDelete::Deleted)
    }
}

#[async_trait]
impl ArticleRepository for FakeRepositories {
    async fn find(&self, id: i64) -> Result<Option<Article>, String> {
        Ok(self
            .state
            .lock()
            .unwrap()
            .articles
            .iter()
            .find(|a| a.id == id)
            .cloned())
    }

    async fn create(&self, record: ArticleRecord) -> Result<Article, String> {
        let mut state = self.state.lock().unwrap();
        let id = RepositoryState::next_id(&mut state.next_article_id);
        let article = Article::new(
            id,
            &record.title,
            &record.description,
            record.category_id,
            record.cover_media_id,
            &record.body,
            record.now,
            record.now,
        )
        .map_err(|e| e.to_string())?;
        state.articles.push(article.clone());
        Ok(article)
    }

    async fn update(&self, id: i64, record: ArticleRecord) -> Result<Option<Article>, String> {
        let mut state = self.state.lock().unwrap();
        let Some(article) = state.articles.iter_mut().find(|a| a.id == id) else {
            return Ok(None);
        };
        article.title = record.title;
        article.description = record.description;
        article.category_id = record.category_id;
        article.cover_media_id = record.cover_media_id;
        article.body = record.body;
        article.updated_at = record.now;
        Ok(Some(article.clone()))
    }

    async fn save(
        &self,
        id: Option<i64>,
        record: ArticleRecord,
        referenced_media: &[i64],
    ) -> Result<ArticleSave, String> {
        // The fake has no transaction: it checks the claim first and only
        // then writes, which gives the same all-or-nothing result.
        let article_id = match id {
            Some(id) => id,
            None => ArticleRepository::create(self, record.clone()).await?.id,
        };
        let outcome = MediaRepository::claim_and_cleanup(
            self,
            article_id,
            referenced_media,
            referenced_media,
        )
        .await?;
        let claim = match outcome {
            Ok(claim) => claim,
            Err(objections) => {
                if id.is_none() {
                    ArticleRepository::delete(self, article_id).await?;
                }
                return Ok(ArticleSave::MediaRejected(objections));
            }
        };
        let saved = match id {
            Some(id) => ArticleRepository::update(self, id, record).await?,
            None => ArticleRepository::find(self, article_id).await?,
        };
        Ok(match saved {
            Some(article) => ArticleSave::Saved {
                article,
                removed_keys: claim.deleted_keys,
            },
            None => ArticleSave::NotFound,
        })
    }

    async fn delete(&self, id: i64) -> Result<bool, String> {
        let mut state = self.state.lock().unwrap();
        let before = state.articles.len();
        state.articles.retain(|a| a.id != id);
        Ok(state.articles.len() != before)
    }

    async fn list(
        &self,
        category_id: Option<i64>,
        search: Option<&str>,
    ) -> Result<Vec<Article>, String> {
        let mut articles = self
            .state
            .lock()
            .unwrap()
            .articles
            .iter()
            .filter(|a| category_id.is_none_or(|id| a.category_id == id))
            .filter(|a| match search {
                None => true,
                Some(fragment) => a
                    .title
                    .to_ascii_lowercase()
                    .contains(&fragment.to_ascii_lowercase()),
            })
            .cloned()
            .collect::<Vec<_>>();
        articles.sort_by_key(|article| std::cmp::Reverse(article.created_at));
        Ok(articles)
    }

    async fn count(&self) -> Result<u64, String> {
        Ok(self.state.lock().unwrap().articles.len() as u64)
    }

    async fn nth_by_id(&self, index: u64) -> Result<Option<Article>, String> {
        let mut articles = self.state.lock().unwrap().articles.clone();
        articles.sort_by_key(|article| article.id);
        Ok(articles.into_iter().nth(index as usize))
    }
}

#[async_trait]
impl MediaRepository for FakeRepositories {
    async fn find(&self, id: i64) -> Result<Option<ArticleMedia>, String> {
        Ok(self
            .state
            .lock()
            .unwrap()
            .media
            .iter()
            .find(|m| m.id == id)
            .cloned())
    }

    async fn list_for_article(&self, article_id: i64) -> Result<Vec<ArticleMedia>, String> {
        let mut media = self
            .state
            .lock()
            .unwrap()
            .media
            .iter()
            .filter(|m| m.article_id == Some(article_id))
            .cloned()
            .collect::<Vec<_>>();
        media.sort_by_key(|m| m.id);
        Ok(media)
    }

    async fn create(&self, record: ArticleMediaRecord) -> Result<ArticleMedia, String> {
        if self
            .fail_media_create
            .load(std::sync::atomic::Ordering::SeqCst)
        {
            return Err("media insert failed".into());
        }
        let mut state = self.state.lock().unwrap();
        let id = RepositoryState::next_id(&mut state.next_media_id);
        let media = ArticleMedia::new(
            id,
            None,
            record.kind,
            &record.storage_key,
            &record.content_type,
            record.byte_size,
            record.now,
        )
        .map_err(|e| e.to_string())?;
        state.media.push(media.clone());
        Ok(media)
    }

    async fn claim_and_cleanup(
        &self,
        article_id: i64,
        claim_ids: &[i64],
        keep_ids: &[i64],
    ) -> Result<Result<MediaClaim, Vec<(i64, ClaimObjection)>>, String> {
        let mut state = self.state.lock().unwrap();
        let mut objections = Vec::new();
        for id in claim_ids {
            match state.media.iter().find(|m| m.id == *id) {
                None => objections.push((*id, ClaimObjection::UnknownMedia)),
                Some(m) if m.article_id.is_some_and(|owner| owner != article_id) => {
                    objections.push((*id, ClaimObjection::ClaimedByOtherArticle))
                }
                _ => {}
            }
        }
        if !objections.is_empty() {
            return Ok(Err(objections));
        }
        let mut claim = MediaClaim::default();
        for media in state.media.iter_mut() {
            if claim_ids.contains(&media.id) && media.article_id.is_none() {
                media.article_id = Some(article_id);
                claim.claimed_ids.push(media.id);
            }
        }
        claim.claimed_ids.sort();
        let mut removed: Vec<(i64, String)> = state
            .media
            .iter()
            .filter(|m| m.article_id == Some(article_id) && !keep_ids.contains(&m.id))
            .map(|m| (m.id, m.storage_key.clone()))
            .collect();
        removed.sort();
        claim.deleted_ids = removed.iter().map(|(id, _)| *id).collect();
        claim.deleted_keys = removed.into_iter().map(|(_, key)| key).collect();
        state
            .media
            .retain(|m| !(m.article_id == Some(article_id) && !keep_ids.contains(&m.id)));
        Ok(Ok(claim))
    }

    async fn unclaimed_before(&self, before: DateTime<Utc>) -> Result<Vec<ArticleMedia>, String> {
        Ok(self
            .state
            .lock()
            .unwrap()
            .media
            .iter()
            .filter(|m| m.article_id.is_none() && m.created_at < before)
            .cloned()
            .collect())
    }

    async fn delete(&self, id: i64) -> Result<bool, String> {
        let mut state = self.state.lock().unwrap();
        let before = state.media.len();
        state.media.retain(|m| m.id != id);
        Ok(state.media.len() != before)
    }

    async fn delete_unclaimed(&self, id: i64) -> Result<bool, String> {
        let mut state = self.state.lock().unwrap();
        let before = state.media.len();
        state
            .media
            .retain(|m| !(m.id == id && m.article_id.is_none()));
        Ok(state.media.len() != before)
    }
}

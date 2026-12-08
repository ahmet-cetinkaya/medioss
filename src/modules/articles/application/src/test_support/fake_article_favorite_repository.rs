use std::collections::HashSet;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use kernel::UserId;

use super::FakeRepositories;
use crate::ports::ArticleFavoriteRepository;

#[async_trait]
impl ArticleFavoriteRepository for FakeRepositories {
    async fn add(
        &self,
        user_id: UserId,
        article_id: i64,
        created_at: DateTime<Utc>,
    ) -> Result<(), String> {
        let mut state = self.favorites.lock().unwrap();
        let exists = state
            .iter()
            .any(|(user, article, _)| *user == user_id && *article == article_id);
        if !exists {
            state.push((user_id, article_id, created_at));
        }
        Ok(())
    }

    async fn remove(&self, user_id: UserId, article_id: i64) -> Result<bool, String> {
        let mut state = self.favorites.lock().unwrap();
        let before = state.len();
        state.retain(|(user, article, _)| !(*user == user_id && *article == article_id));
        Ok(state.len() != before)
    }

    async fn list_for_user(&self, user_id: UserId) -> Result<Vec<i64>, String> {
        let all = self.favorites.lock().unwrap();
        let mut rows: Vec<_> = all.iter().filter(|(user, _, _)| *user == user_id).collect();
        rows.sort_by_key(|(_, article, created_at)| std::cmp::Reverse((*created_at, *article)));
        Ok(rows.into_iter().map(|(_, article, _)| *article).collect())
    }

    async fn ids_for_user(&self, user_id: UserId) -> Result<HashSet<i64>, String> {
        Ok(self.list_for_user(user_id).await?.into_iter().collect())
    }

    async fn delete_for_article(&self, article_id: i64) -> Result<u64, String> {
        let mut state = self.favorites.lock().unwrap();
        let before = state.len();
        state.retain(|(_, article, _)| *article != article_id);
        Ok((before - state.len()) as u64)
    }

    async fn delete_all_for_user(&self, user_id: UserId) -> Result<u64, String> {
        let mut state = self.favorites.lock().unwrap();
        let before = state.len();
        state.retain(|(user, _, _)| *user != user_id);
        Ok((before - state.len()) as u64)
    }
}

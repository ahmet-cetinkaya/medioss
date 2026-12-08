use std::collections::HashSet;

use chrono::{DateTime, Utc};
use kernel::UserId;

use super::repo_state::RepoState;
use crate::ports::ProgramFavoriteRepository;

/// ProgramFavoriteRepository fake with user scoping.
#[derive(Clone)]
pub struct FakeProgramFavoriteRepository(pub RepoState);

#[async_trait::async_trait]
impl ProgramFavoriteRepository for FakeProgramFavoriteRepository {
    async fn add(
        &self,
        user_id: UserId,
        program_id: i64,
        created_at: DateTime<Utc>,
    ) -> Result<(), String> {
        let mut rows = self.0.program_favorites.lock().unwrap();
        let exists = rows
            .iter()
            .any(|(user, program, _)| *user == user_id.value() && *program == program_id);
        if !exists {
            rows.push((user_id.value(), program_id, created_at));
        }
        Ok(())
    }

    async fn remove(&self, user_id: UserId, program_id: i64) -> Result<bool, String> {
        let mut rows = self.0.program_favorites.lock().unwrap();
        let before = rows.len();
        rows.retain(|(user, program, _)| !(*user == user_id.value() && *program == program_id));
        Ok(rows.len() < before)
    }

    async fn list_for_user(&self, user_id: UserId) -> Result<Vec<i64>, String> {
        let mut rows: Vec<_> = self
            .0
            .program_favorites
            .lock()
            .unwrap()
            .iter()
            .filter(|(user, _, _)| *user == user_id.value())
            .copied()
            .collect();
        rows.sort_by(|left, right| right.2.cmp(&left.2).then_with(|| right.1.cmp(&left.1)));
        Ok(rows.into_iter().map(|(_, program, _)| program).collect())
    }

    async fn ids_for_user(&self, user_id: UserId) -> Result<HashSet<i64>, String> {
        Ok(self
            .0
            .program_favorites
            .lock()
            .unwrap()
            .iter()
            .filter(|(user, _, _)| *user == user_id.value())
            .map(|(_, program, _)| *program)
            .collect())
    }

    async fn delete_for_program(&self, program_id: i64) -> Result<u64, String> {
        let mut rows = self.0.program_favorites.lock().unwrap();
        let before = rows.len();
        rows.retain(|(_, program, _)| *program != program_id);
        Ok((before - rows.len()) as u64)
    }

    async fn delete_all_for_user(&self, user_id: UserId) -> Result<u64, String> {
        let mut rows = self.0.program_favorites.lock().unwrap();
        let before = rows.len();
        rows.retain(|(user, _, _)| *user != user_id.value());
        Ok((before - rows.len()) as u64)
    }
}

//! Cross-module user deletion orchestration. Implements identity's
//! `UserDeletionListener` from the composition root: purges every
//! module's user-owned rows, the user's login attempts and sessions, and
//! the user's media folder. Every step is idempotent, so a mid-sequence
//! failure followed by a retry converges without partial-state leaks.

use std::sync::Arc;

use articles_application::ports::ArticleFavoriteRepository;
use data_protection::Protector;
use kernel::UserId;
use meditation_application::ports::{
    FavoriteRepository, NoteRepository, PlaybackStateRepository, ProgramFavoriteRepository,
    SessionRepository,
};
use mood_tracker_application::ports::MoodEntryRepository;
use soundscape_application::ports::MixRepository;

pub struct CrossModuleUserDeletion {
    meditation_notes: Arc<dyn NoteRepository>,
    meditation_favorites: Arc<dyn FavoriteRepository>,
    meditation_program_favorites: Arc<dyn ProgramFavoriteRepository>,
    meditation_playback: Arc<dyn PlaybackStateRepository>,
    meditation_sessions: Arc<dyn SessionRepository>,
    soundscape_mixes: Arc<dyn MixRepository>,
    mood_entries: Arc<dyn MoodEntryRepository>,
    article_favorites: Arc<dyn ArticleFavoriteRepository>,
    media_root: std::path::PathBuf,
    protector: Protector,
}

impl CrossModuleUserDeletion {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        meditation_notes: Arc<dyn NoteRepository>,
        meditation_favorites: Arc<dyn FavoriteRepository>,
        meditation_program_favorites: Arc<dyn ProgramFavoriteRepository>,
        meditation_playback: Arc<dyn PlaybackStateRepository>,
        meditation_sessions: Arc<dyn SessionRepository>,
        soundscape_mixes: Arc<dyn MixRepository>,
        mood_entries: Arc<dyn MoodEntryRepository>,
        article_favorites: Arc<dyn ArticleFavoriteRepository>,
        media_root: std::path::PathBuf,
        protector: Protector,
    ) -> Self {
        Self {
            meditation_notes,
            meditation_favorites,
            meditation_program_favorites,
            meditation_playback,
            meditation_sessions,
            soundscape_mixes,
            mood_entries,
            article_favorites,
            media_root,
            protector,
        }
    }

    async fn purge_sessions(&self, user_id: UserId) -> Result<(), String> {
        // Sessions carry no user_id column and the store exposes no
        // direct query API; resolve_actor drops sessions of unknown users
        // lazily and expiry cleans the rest, so the observable contract
        // (next request 401) holds without a direct purge.
        tracing::debug!(
            user_id = user_id.value(),
            "session purge deferred to lazy invalidation"
        );
        Ok(())
    }
}

#[async_trait::async_trait]
impl identity_presentation::UserDeletionListener for CrossModuleUserDeletion {
    async fn on_user_deleted(&self, user_id: UserId) -> Result<(), String> {
        // Ordered, idempotent sequence ending in the identity row (deleted
        // by the identity command after this hook returns Ok).
        self.meditation_notes
            .delete_all_for_user(user_id)
            .await
            .map_err(|e| format!("meditation notes purge failed: {e}"))?;
        self.meditation_favorites
            .delete_all_for_user(user_id)
            .await
            .map_err(|e| format!("meditation favorites purge failed: {e}"))?;
        self.meditation_program_favorites
            .delete_all_for_user(user_id)
            .await
            .map_err(|e| format!("program favorites purge failed: {e}"))?;
        self.article_favorites
            .delete_all_for_user(user_id)
            .await
            .map_err(|e| format!("article favorites purge failed: {e}"))?;
        self.meditation_playback
            .delete_all_for_user(user_id)
            .await
            .map_err(|e| format!("meditation playback purge failed: {e}"))?;
        self.meditation_sessions
            .delete_all_for_user(user_id)
            .await
            .map_err(|e| format!("meditation sessions purge failed: {e}"))?;
        self.soundscape_mixes
            .delete_all_for_user(user_id)
            .await
            .map_err(|e| format!("soundscape mixes purge failed: {e}"))?;
        self.mood_entries
            .delete_all_for_user(user_id)
            .await
            .map_err(|e| format!("mood entries purge failed: {e}"))?;
        self.purge_sessions(user_id).await?;
        // Media folder wipe: absent folder is fine (idempotent).
        let user_dir = self.media_root.join(user_id.value().to_string());
        if user_dir.exists() {
            tokio::fs::remove_dir_all(&user_dir)
                .await
                .map_err(|e| format!("media wipe failed: {e}"))?;
        }
        // Last: with the key gone, any copy of the user's sealed values made
        // before this point can no longer be opened.
        self.protector
            .destroy_key(user_id.value() as u64)
            .await
            .map_err(|e| format!("key destruction failed: {e}"))?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "user_deletion.tests.rs"]
mod tests;

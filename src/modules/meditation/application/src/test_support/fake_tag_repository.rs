use std::collections::HashMap;

use super::repo_state::RepoState;
use crate::ports::{Tag, TagRepository, TagWriteError};

/// TagRepository fake.
#[derive(Clone)]
pub struct FakeTagRepository(pub RepoState);

#[async_trait::async_trait]
impl TagRepository for FakeTagRepository {
    async fn insert(&self, name: String, folded_name: String) -> Result<Tag, TagWriteError> {
        let mut rows = self.0.tags.lock().unwrap();
        if rows.iter().any(|tag| tag.folded_name == folded_name) {
            return Err(TagWriteError::Duplicate);
        }
        let id = RepoState::next_id(&rows, |tag| tag.id);
        let tag = Tag {
            id,
            name,
            folded_name,
        };
        rows.push(tag.clone());
        Ok(tag)
    }

    async fn rename(
        &self,
        id: i64,
        name: String,
        folded_name: String,
    ) -> Result<bool, TagWriteError> {
        let mut rows = self.0.tags.lock().unwrap();
        if rows
            .iter()
            .any(|tag| tag.id != id && tag.folded_name == folded_name)
        {
            return Err(TagWriteError::Duplicate);
        }
        let Some(tag) = rows.iter_mut().find(|tag| tag.id == id) else {
            return Ok(false);
        };
        tag.name = name;
        tag.folded_name = folded_name;
        Ok(true)
    }

    async fn find_by_id(&self, id: i64) -> Result<Option<Tag>, String> {
        Ok(self
            .0
            .tags
            .lock()
            .unwrap()
            .iter()
            .find(|tag| tag.id == id)
            .cloned())
    }

    async fn list_all(&self) -> Result<Vec<Tag>, String> {
        let mut rows = self.0.tags.lock().unwrap().clone();
        rows.sort_by(|a, b| a.folded_name.cmp(&b.folded_name));
        Ok(rows)
    }

    async fn list_after(&self, after: Option<(&str, i64)>) -> Result<(Vec<Tag>, usize), String> {
        let rows = self.list_all().await?;
        // The fake orders by folded name, so the position is looked up there.
        let start = after.map_or(0, |(name, id)| {
            let key = (name.to_lowercase(), id);
            rows.partition_point(|tag| (tag.folded_name.clone(), tag.id) <= key)
        });
        Ok((rows, start))
    }

    async fn delete(&self, id: i64) -> Result<bool, String> {
        let mut rows = self.0.tags.lock().unwrap();
        let len = rows.len();
        rows.retain(|tag| tag.id != id);
        self.0
            .tag_links
            .lock()
            .unwrap()
            .retain(|(_, tag)| *tag != id);
        Ok(rows.len() != len)
    }

    async fn set_for_meditation(&self, meditation_id: i64, tag_ids: &[i64]) -> Result<(), String> {
        let mut links = self.0.tag_links.lock().unwrap();
        links.retain(|(meditation, _)| *meditation != meditation_id);
        for tag_id in tag_ids {
            links.push((meditation_id, *tag_id));
        }
        Ok(())
    }

    async fn links_by_meditation(&self) -> Result<HashMap<i64, Vec<i64>>, String> {
        let mut grouped: HashMap<i64, Vec<i64>> = HashMap::new();
        for (meditation_id, tag_id) in self.0.tag_links.lock().unwrap().iter() {
            grouped.entry(*meditation_id).or_default().push(*tag_id);
        }
        Ok(grouped)
    }

    async fn delete_links_for_meditation(&self, meditation_id: i64) -> Result<u64, String> {
        let mut links = self.0.tag_links.lock().unwrap();
        let len = links.len();
        links.retain(|(meditation, _)| *meditation != meditation_id);
        Ok((len - links.len()) as u64)
    }
}

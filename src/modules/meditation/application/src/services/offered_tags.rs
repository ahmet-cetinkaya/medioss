use std::collections::{HashMap, HashSet};

use crate::ports::{MeditationRepository, Tag, TagRepository};
use crate::ApplicationError;

/// The tags a member is offered: those carried by at least one listed
/// meditation, ordered by folded name, with each listed meditation's tag ids.
pub(crate) struct OfferedTags {
    pub tags: Vec<Tag>,
    pub links: HashMap<i64, Vec<i64>>,
}

pub(crate) async fn offered_tags(
    meditations: &dyn MeditationRepository,
    tags: &dyn TagRepository,
) -> Result<OfferedTags, ApplicationError> {
    let listed: HashSet<i64> = meditations
        .list_all()
        .await
        .map_err(ApplicationError::Repository)?
        .iter()
        .map(|meditation| meditation.id())
        .collect();
    let mut links = tags
        .links_by_meditation()
        .await
        .map_err(ApplicationError::Repository)?;
    links.retain(|meditation_id, _| listed.contains(meditation_id));
    let in_use: HashSet<i64> = links.values().flatten().copied().collect();
    let tags = tags
        .list_all()
        .await
        .map_err(ApplicationError::Repository)?
        .into_iter()
        .filter(|tag| in_use.contains(&tag.id))
        .collect();
    Ok(OfferedTags { tags, links })
}

#[cfg(test)]
#[path = "offered_tags.tests.rs"]
mod tests;

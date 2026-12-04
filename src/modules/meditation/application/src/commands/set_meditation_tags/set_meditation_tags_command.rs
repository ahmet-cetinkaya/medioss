#[derive(Debug, Clone)]
pub struct SetMeditationTagsCommand {
    pub meditation_id: i64,
    pub tag_ids: Vec<i64>,
}

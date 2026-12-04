#[derive(Debug, Clone)]
pub struct RenameTagCommand {
    pub tag_id: i64,
    pub name: String,
}

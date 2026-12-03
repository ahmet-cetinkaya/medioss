/// Deletes one unclaimed upload (explicit editor discard). Claimed media
/// is refused; article deletion owns that path (spec FR-018 support).
#[derive(Debug, Clone)]
pub struct DeleteOrphanMediaCommand {
    pub id: i64,
}

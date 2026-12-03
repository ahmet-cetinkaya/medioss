/// Deletes uploads that were never claimed by any article save and are
/// older than the TTL (spec data-model: abandoned-editor leak).
#[derive(Debug, Clone)]
pub struct SweepAbandonedMediaCommand {
    /// Unclaimed media created strictly before this instant is deleted.
    pub before: chrono::DateTime<chrono::Utc>,
}

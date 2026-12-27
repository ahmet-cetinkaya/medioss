use async_trait::async_trait;
use chrono::{DateTime, Utc};

use super::{MemberMove, MoveRefusal};

/// A meditation's membership in a program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Membership {
    /// Row id; breaks a tie between equal positions.
    pub id: i64,
    pub program_id: i64,
    pub meditation_id: i64,
    pub added_at: DateTime<Utc>,
    /// Zero-based display order within the program (gaps allowed).
    pub position: i64,
}

/// Persists program memberships.
#[async_trait]
pub trait MembershipRepository: Send + Sync {
    /// Adds a meditation to a program (appended after the current last
    /// position). Idempotent on the (program, meditation)
    /// pair: a repeat add returns the existing membership's row id.
    async fn add(
        &self,
        program_id: i64,
        meditation_id: i64,
        added_at: DateTime<Utc>,
    ) -> Result<i64, String>;

    /// Removes a membership; `false` when the pair is not a member.
    async fn remove(&self, program_id: i64, meditation_id: i64) -> Result<bool, String>;

    /// Lists a program's meditations, ordered by `position` then row id.
    async fn list_by_program(&self, program_id: i64) -> Result<Vec<Membership>, String>;

    /// Every membership of every program, for answers that need all programs
    /// at once.
    async fn list_all(&self) -> Result<Vec<Membership>, String>;

    /// At most `count` members after the `(position, row id)` key, in program
    /// order.
    async fn list_page(
        &self,
        program_id: i64,
        after: Option<(i64, i64)>,
        count: usize,
    ) -> Result<Vec<Membership>, String>;

    async fn count_by_program(&self, program_id: i64) -> Result<usize, String>;

    /// Applies [`MemberMove::new_positions`] to the program in one transaction.
    async fn move_member(
        &self,
        program_id: i64,
        step: MemberMove,
    ) -> Result<Result<(), MoveRefusal>, String>;

    /// Removes every program membership of a meditation; returns the number
    /// removed.
    async fn remove_for_meditation(&self, meditation_id: i64) -> Result<u64, String>;

    /// The meditation's first (earliest `added_at`) program membership —
    /// its home program, used to resume "continue this program" links.
    async fn first_program_for_meditation(&self, meditation_id: i64)
        -> Result<Option<i64>, String>;

    /// Every meditation's home program in one pass: meditation id →
    /// (program id, program has a cover). Library-scale callers must use
    /// this instead of per-meditation `first_program_for_meditation`.
    async fn home_programs(&self) -> Result<std::collections::HashMap<i64, (i64, bool)>, String>;
}

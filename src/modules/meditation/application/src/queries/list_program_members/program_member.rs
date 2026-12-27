use crate::ports::{Membership, Tag};

/// One meditation of a program with its tags, so that the tag dialog needs no
/// other list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgramMember {
    pub membership: Membership,
    /// Ordered by name.
    pub tags: Vec<Tag>,
}

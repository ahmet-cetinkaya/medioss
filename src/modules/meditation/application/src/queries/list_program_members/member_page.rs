use kernel::Page;

use super::ProgramMember;

/// One batch of a program's meditations and the number of all of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberPage {
    pub page: Page<ProgramMember>,
    pub total: usize,
}

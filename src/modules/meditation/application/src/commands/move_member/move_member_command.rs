use crate::ports::MemberMove;

#[derive(Debug, Clone, Copy)]
pub struct MoveMemberCommand {
    pub program_id: i64,
    pub step: MemberMove,
}

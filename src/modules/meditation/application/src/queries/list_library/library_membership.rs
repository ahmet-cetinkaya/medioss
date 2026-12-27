/// Which meditations a library list is limited to by program membership.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LibraryMembership {
    #[default]
    Any,
    /// Only meditations that belong to no program.
    Unassigned,
    /// Only meditations this program does not hold yet.
    NotInProgram(i64),
}

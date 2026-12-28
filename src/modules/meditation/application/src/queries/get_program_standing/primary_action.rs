/// A program's main action and the meditation it opens (spec 0009, FR-039).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimaryAction {
    /// The program has no meditations.
    Unavailable,
    Start(i64),
    Continue(i64),
    PlayAgain(i64),
}

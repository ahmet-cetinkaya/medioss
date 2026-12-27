/// The order a program list is read in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ProgramOrder {
    /// By title.
    #[default]
    Title,
    /// By category, uncategorized last, then by title: further batches only
    /// add to the last group shown or start a later one (spec FR-033).
    Category,
}

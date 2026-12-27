use crate::ports::Program;

/// A program of one batch, with the caller's completed share.
#[derive(Debug, Clone, PartialEq)]
pub struct ListedProgram {
    pub program: Program,
    pub progress: f64,
}

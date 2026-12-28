use super::PrimaryAction;

/// Where the caller stands in one program, judged from all its meditations.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProgramStanding {
    /// Completed share; `0.0` for a program without meditations.
    pub progress: f64,
    pub primary_action: PrimaryAction,
}

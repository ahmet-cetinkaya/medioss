/// Where the caller stands in a program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgramState {
    NotStarted,
    InProgress,
    Completed,
}

impl ProgramState {
    pub fn of(progress: f64) -> Self {
        if progress >= 1.0 {
            Self::Completed
        } else if progress > 0.0 {
            Self::InProgress
        } else {
            Self::NotStarted
        }
    }
}

#[cfg(test)]
#[path = "program_state.tests.rs"]
mod tests;

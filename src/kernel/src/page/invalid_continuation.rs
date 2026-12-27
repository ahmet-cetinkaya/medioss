/// A continuation that no list of this server handed out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidContinuation;

impl std::fmt::Display for InvalidContinuation {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("unreadable list continuation")
    }
}

impl std::error::Error for InvalidContinuation {}

#[cfg(test)]
#[path = "invalid_continuation.tests.rs"]
mod tests;

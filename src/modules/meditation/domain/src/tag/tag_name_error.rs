/// Why a tag name is not acceptable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TagNameError {
    #[error("tag name must not be empty")]
    Empty,
    #[error("tag name is too long")]
    TooLong,
    #[error("tag name must not contain control or invisible characters")]
    ControlCharacter,
}

pub struct Unreadable;

impl Unreadable {
    /// Markers start with NUL, so no member can type one (the validators
    /// reject it). The UI replaces them with localized text.
    pub const NOTE: &'static str = "\0unreadable:note";
    pub const NAME: &'static str = "\0unreadable:name";

    pub fn is_unreadable(value: &str) -> bool {
        value == Self::NOTE || value == Self::NAME
    }
}

#[cfg(test)]
#[path = "unreadable.tests.rs"]
mod tests;

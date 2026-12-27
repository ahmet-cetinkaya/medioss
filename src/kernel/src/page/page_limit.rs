/// How many items one batch of a list may hold (spec 0017, FR-002).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageLimit(usize);

impl PageLimit {
    pub const DEFAULT: usize = 50;
    pub const MAX: usize = 100;

    /// `None` outside 1..=[`Self::MAX`]; a caller is refused rather than
    /// silently given another size.
    pub fn new(size: usize) -> Option<Self> {
        (1..=Self::MAX).contains(&size).then_some(Self(size))
    }

    pub fn get(self) -> usize {
        self.0
    }
}

impl Default for PageLimit {
    fn default() -> Self {
        Self(Self::DEFAULT)
    }
}

#[cfg(test)]
#[path = "page_limit.tests.rs"]
mod tests;

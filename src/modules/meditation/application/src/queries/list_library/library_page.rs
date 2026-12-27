use kernel::Page;

use super::LibraryEntry;

/// One batch of the library, with the number of all matches.
#[derive(Debug, Clone)]
pub struct LibraryPage {
    pub page: Page<LibraryEntry>,
    pub total: usize,
}

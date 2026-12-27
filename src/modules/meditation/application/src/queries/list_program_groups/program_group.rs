use kernel::Page;

use crate::ports::Category;
use crate::queries::list_programs::ListedProgram;

/// One category row of the overview with the first programs in it.
#[derive(Debug, Clone, PartialEq)]
pub struct ProgramGroup {
    /// `None` for the programs without a category.
    pub category: Option<Category>,
    /// Continues through the plain program list filtered by this category.
    pub programs: Page<ListedProgram>,
}

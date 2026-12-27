use kernel::Continuation;

use crate::ports::Program;

/// Where a title-ordered program list continues after `last`; the program
/// list and the overview rows hand out the same text.
pub(crate) fn program_continuation(last: &Program) -> Continuation {
    Continuation::new([
        String::new(),
        String::new(),
        last.title.clone(),
        last.id.to_string(),
    ])
}

#[cfg(test)]
#[path = "program_continuation.tests.rs"]
mod tests;

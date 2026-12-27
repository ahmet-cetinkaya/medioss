use kernel::{Continuation, InvalidContinuation};

use crate::ports::Program;
use crate::services::program_continuation;

const NO_CATEGORY: &str = "";

/// Where a program list continues: the last program's title and id, and in
/// category order the category it was listed under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProgramCursor {
    pub title: String,
    pub id: i64,
    /// `None` outside category order and for an uncategorized program.
    pub category: Option<(String, i64)>,
}

impl ProgramCursor {
    pub(crate) fn of(program: &Program, category: Option<(&str, i64)>) -> Continuation {
        let Some((name, id)) = category else {
            return program_continuation(program);
        };
        Continuation::new([
            name.to_owned(),
            id.to_string(),
            program.title.clone(),
            program.id.to_string(),
        ])
    }

    pub(crate) fn parse(continuation: &Continuation) -> Result<Self, InvalidContinuation> {
        let [category_name, category_id, title, id] = continuation.fields()?;
        let number = |text: &str| text.parse::<i64>().map_err(|_| InvalidContinuation);
        let category = match category_id {
            NO_CATEGORY => None,
            text => Some((category_name.to_owned(), number(text)?)),
        };
        Ok(Self {
            title: title.to_owned(),
            id: number(id)?,
            category,
        })
    }
}

#[cfg(test)]
#[path = "program_cursor.tests.rs"]
mod tests;

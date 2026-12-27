use kernel::Continuation;

use crate::ApplicationError;

const UNREADABLE_CONTINUATION: &str = "unreadable list continuation";

/// Where a name-ordered list continues: the last item's name and id.
pub(crate) fn name_continuation(name: &str, id: i64) -> Continuation {
    Continuation::new([name.to_owned(), id.to_string()])
}

pub(crate) fn name_cursor(
    after: Option<&Continuation>,
) -> Result<Option<(String, i64)>, ApplicationError> {
    let Some(continuation) = after else {
        return Ok(None);
    };
    let unreadable = || ApplicationError::InvalidInput(UNREADABLE_CONTINUATION);
    let [name, id] = continuation.fields().map_err(|_| unreadable())?;
    let id = id.parse().map_err(|_| unreadable())?;
    Ok(Some((name.to_owned(), id)))
}

#[cfg(test)]
#[path = "name_cursor.tests.rs"]
mod tests;

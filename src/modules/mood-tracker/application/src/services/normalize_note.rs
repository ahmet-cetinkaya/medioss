use crate::ApplicationError;

pub(crate) fn normalize_note(note: Option<&str>) -> Result<Option<String>, ApplicationError> {
    let Some(note) = note else {
        return Ok(None);
    };
    let note = note.trim();
    if note.is_empty() {
        return Ok(None);
    }
    // A NUL starts the marker the server returns for a note that cannot be
    // read, so no member may send one.
    if note.contains('\0') {
        return Err(ApplicationError::InvalidInput(
            "mood note must not contain a NUL character",
        ));
    }
    if note.chars().count() > 10_000 {
        return Err(ApplicationError::InvalidInput(
            "mood note must be at most 10000 characters",
        ));
    }
    Ok(Some(note.to_owned()))
}

#[cfg(test)]
#[path = "normalize_note.tests.rs"]
mod tests;

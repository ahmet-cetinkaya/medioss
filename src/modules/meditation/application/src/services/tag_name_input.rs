use meditation_domain::{TagName, TagNameError};

use crate::ApplicationError;

/// Parses an admin-typed tag name, naming the reason when it is refused.
pub(crate) fn parse_tag_name(raw: &str) -> Result<TagName, ApplicationError> {
    TagName::parse(raw).map_err(|error| {
        ApplicationError::InvalidInput(match error {
            TagNameError::Empty => "tag name must not be empty",
            TagNameError::TooLong => "tag name must be at most 40 characters",
            TagNameError::ControlCharacter => {
                "tag name must not contain control or invisible characters"
            }
        })
    })
}

#[cfg(test)]
#[path = "tag_name_input.tests.rs"]
mod tests;

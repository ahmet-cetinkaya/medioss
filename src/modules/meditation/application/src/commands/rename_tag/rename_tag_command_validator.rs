use meditation_domain::TagName;

use super::rename_tag_command::RenameTagCommand;
use crate::services::parse_tag_name;
use crate::ApplicationError;

#[derive(Debug, Default, Clone, Copy)]
pub struct RenameTagCommandValidator;

impl RenameTagCommandValidator {
    /// The valid new tag name, or the reason it is refused.
    pub fn validate(&self, command: &RenameTagCommand) -> Result<TagName, ApplicationError> {
        parse_tag_name(&command.name)
    }
}

#[cfg(test)]
#[path = "rename_tag_command_validator.tests.rs"]
mod tests;

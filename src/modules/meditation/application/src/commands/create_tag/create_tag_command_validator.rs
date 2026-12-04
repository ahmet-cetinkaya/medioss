use meditation_domain::TagName;

use super::create_tag_command::CreateTagCommand;
use crate::services::parse_tag_name;
use crate::ApplicationError;

#[derive(Debug, Default, Clone, Copy)]
pub struct CreateTagCommandValidator;

impl CreateTagCommandValidator {
    /// The valid tag name, or the reason it is refused.
    pub fn validate(&self, command: &CreateTagCommand) -> Result<TagName, ApplicationError> {
        parse_tag_name(&command.name)
    }
}

#[cfg(test)]
#[path = "create_tag_command_validator.tests.rs"]
mod tests;

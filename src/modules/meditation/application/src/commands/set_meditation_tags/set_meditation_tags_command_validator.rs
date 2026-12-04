use meditation_domain::MAX_TAGS_PER_MEDITATION;

use super::set_meditation_tags_command::SetMeditationTagsCommand;
use crate::ApplicationError;

#[derive(Debug, Default, Clone, Copy)]
pub struct SetMeditationTagsCommandValidator;

impl SetMeditationTagsCommandValidator {
    /// The chosen tag ids without repeats, in the order given.
    pub fn validate(
        &self,
        command: &SetMeditationTagsCommand,
    ) -> Result<Vec<i64>, ApplicationError> {
        let mut unique: Vec<i64> = Vec::with_capacity(command.tag_ids.len());
        for id in &command.tag_ids {
            if !unique.contains(id) {
                unique.push(*id);
            }
            if unique.len() > MAX_TAGS_PER_MEDITATION {
                return Err(ApplicationError::InvalidInput(
                    "a meditation can have at most 10 tags",
                ));
            }
        }
        Ok(unique)
    }
}

#[cfg(test)]
#[path = "set_meditation_tags_command_validator.tests.rs"]
mod tests;

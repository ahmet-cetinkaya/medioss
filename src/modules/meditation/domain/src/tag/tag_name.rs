use unicode_normalization::UnicodeNormalization;

use super::TagNameError;

pub const MAX_TAG_NAME_LENGTH: usize = 40;
pub const MAX_TAGS_PER_MEDITATION: usize = 10;

/// Invisible format characters that would let two tags look identical: soft
/// hyphen, zero-width and direction marks, bidi controls, word joiners, BOM.
fn is_unwanted_character(character: char) -> bool {
    character.is_control()
        || matches!(
            character,
            '\u{00AD}'
                | '\u{200B}'..='\u{200F}'
                | '\u{202A}'..='\u{202E}'
                | '\u{2060}'..='\u{2064}'
                | '\u{2066}'..='\u{2069}'
                | '\u{FEFF}'
        )
}

/// A valid tag name: whitespace trimmed and collapsed, 1 to 40 characters,
/// no control or invisible characters. Two names are the same tag when their folded forms
/// are equal (spec 0014, same-name rule).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagName(String);

impl TagName {
    pub fn parse(raw: &str) -> Result<Self, TagNameError> {
        if raw.chars().any(is_unwanted_character) {
            return Err(TagNameError::ControlCharacter);
        }
        let collapsed = raw.split_whitespace().collect::<Vec<_>>().join(" ");
        if collapsed.is_empty() {
            return Err(TagNameError::Empty);
        }
        if collapsed.chars().count() > MAX_TAG_NAME_LENGTH {
            return Err(TagNameError::TooLong);
        }
        Ok(Self(collapsed))
    }

    /// The name as the admin typed it, after trimming and collapsing.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The comparison form: case and diacritics folded, with the Turkish
    /// dotted and dotless i mapped to `i`. The Library search fold does not
    /// map the dotless i, so this rule is deliberately its own.
    pub fn folded(&self) -> String {
        self.0
            .chars()
            .map(|c| match c {
                'İ' | 'ı' => 'i',
                other => other,
            })
            .nfkd()
            .filter(|c| !is_combining_mark(*c))
            .flat_map(char::to_lowercase)
            .collect()
    }
}

fn is_combining_mark(c: char) -> bool {
    ('\u{0300}'..='\u{036F}').contains(&c)
}

#[cfg(test)]
#[path = "tag_name.tests.rs"]
mod tests;

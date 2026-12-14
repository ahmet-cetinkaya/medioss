use crate::error::DomainError;

pub const MAX_CATEGORY_NAME_LENGTH: usize = 80;
pub const MAX_TITLE_LENGTH: usize = 200;
pub const MAX_DESCRIPTION_LENGTH: usize = 300;
// Markdown bodies are long-form text; the cap exists so a runaway client
// cannot store unbounded rows, not as a product limit writers should hit.
pub const MAX_BODY_LENGTH: usize = 500_000;

fn bounded(trimmed: &str, max: usize, error: DomainError) -> Result<String, DomainError> {
    if trimmed.is_empty() || trimmed.chars().count() > max {
        return Err(error);
    }
    Ok(trimmed.to_owned())
}

pub fn valid_category_name(name: &str) -> Result<String, DomainError> {
    bounded(
        name.trim(),
        MAX_CATEGORY_NAME_LENGTH,
        DomainError::InvalidCategoryName,
    )
}

pub fn valid_title(title: &str) -> Result<String, DomainError> {
    bounded(title.trim(), MAX_TITLE_LENGTH, DomainError::InvalidTitle)
}

pub fn valid_description(description: &str) -> Result<String, DomainError> {
    let trimmed = description.trim();
    if trimmed.chars().count() > MAX_DESCRIPTION_LENGTH {
        return Err(DomainError::InvalidDescription);
    }
    Ok(trimmed.to_owned())
}

pub fn valid_body(body: &str) -> Result<String, DomainError> {
    // An empty or media-only body is a valid article (spec FR-008).
    let body = body.trim();
    if body.chars().count() > MAX_BODY_LENGTH {
        return Err(DomainError::InvalidBody);
    }
    Ok(body.to_owned())
}

#[cfg(test)]
#[path = "valid_text.tests.rs"]
mod tests;

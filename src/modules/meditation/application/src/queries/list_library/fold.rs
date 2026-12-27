use unicode_normalization::UnicodeNormalization;

pub(crate) fn fold(text: &str) -> String {
    text.nfkd()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .flat_map(char::to_lowercase)
        // Turkish dotless i has no decomposition; search treats it as i.
        .map(|c| if c == 'ı' { 'i' } else { c })
        .collect()
}

#[cfg(test)]
#[path = "fold.tests.rs"]
mod tests;

/// How many characters of a body the list reads to build an excerpt. Enough
/// to pass a few embeds and headings, small next to a 500 000-character body.
pub const EXCERPT_SOURCE_LENGTH: usize = 2_000;
/// The longest excerpt, in characters, including the closing ellipsis.
pub const MAX_EXCERPT_LENGTH: usize = 140;

const ELLIPSIS: char = '…';

/// A short plain-text summary of a Markdown body for a list card: the first
/// words of the text, without embeds, code, headings' hashes, link targets or
/// emphasis marks, cut at a word boundary.
pub fn excerpt(body: &str) -> String {
    let mut text = String::new();
    let mut in_code_block = false;
    for line in body.lines() {
        let line = line.trim();
        if line.starts_with("```") || line.starts_with("~~~") {
            in_code_block = !in_code_block;
            continue;
        }
        if in_code_block || line.is_empty() || line.starts_with("![") || is_table_line(line) {
            continue;
        }
        let words = plain_text(line);
        if words.is_empty() {
            continue;
        }
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&words);
        if text.chars().count() > MAX_EXCERPT_LENGTH {
            break;
        }
    }
    shorten(&text)
}

/// A Markdown table row (`| a | b |`) or its separator (`---|---`): cells are
/// not prose, so they never feed an excerpt.
fn is_table_line(line: &str) -> bool {
    line.starts_with('|')
        || (line.contains('|') && line.chars().all(|c| matches!(c, '|' | '-' | ':' | ' ')))
}

/// Whether the character after a `<` begins an HTML tag, comment or closing
/// tag. A lone `<` (as in "a < b") is plain text.
fn begins_tag(next: Option<&char>) -> bool {
    next.is_some_and(|c| c.is_ascii_alphabetic() || matches!(c, '/' | '!'))
}

/// One line without its block marker (`#`, `>`, list bullet), link targets,
/// inline embeds, HTML tags and emphasis characters, spaces collapsed.
fn plain_text(line: &str) -> String {
    let line = line
        .trim_start_matches(['#', '>'])
        .trim_start_matches(['-', '*', '+'])
        .trim();
    let mut plain = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(character) = chars.next() {
        match character {
            '!' if chars.peek() == Some(&'[') => skip_bracketed(&mut chars),
            '[' => {}
            ']' if chars.peek() == Some(&'(') => skip_until(&mut chars, ')'),
            '<' if begins_tag(chars.peek()) => skip_until(&mut chars, '>'),
            '*' | '_' | '`' | '~' | '\\' => {}
            other => plain.push(other),
        }
    }
    plain.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Skips `[alt](target)` after the `!` of an inline image.
fn skip_bracketed(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) {
    chars.next();
    skip_until(chars, ']');
    if chars.peek() == Some(&'(') {
        skip_until(chars, ')');
    }
}

/// Consumes characters up to and including `end`.
fn skip_until(chars: &mut std::iter::Peekable<std::str::Chars<'_>>, end: char) {
    for character in chars.by_ref() {
        if character == end {
            break;
        }
    }
}

fn shorten(text: &str) -> String {
    if text.chars().count() <= MAX_EXCERPT_LENGTH {
        return text.to_owned();
    }
    let kept: String = text.chars().take(MAX_EXCERPT_LENGTH - 1).collect();
    let cut = kept
        .rfind(' ')
        .map_or(kept.as_str(), |space| &kept[..space]);
    format!(
        "{}{ELLIPSIS}",
        cut.trim_end_matches([',', ';', ':', '.', ' '])
    )
}

#[cfg(test)]
#[path = "excerpt.tests.rs"]
mod tests;

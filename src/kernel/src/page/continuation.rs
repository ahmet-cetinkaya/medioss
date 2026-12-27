use std::fmt::Write;

use super::InvalidContinuation;

const FIELD_SEPARATOR: char = '.';

/// Where the next batch of a list starts: the sort key of the last item
/// returned (ADR 0001). The text form is one hex group per key field, so it
/// fits a request header whatever the names in it hold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Continuation(Vec<String>);

impl Continuation {
    pub fn new(fields: impl IntoIterator<Item = String>) -> Self {
        Self(fields.into_iter().collect())
    }

    pub fn parse(text: &str) -> Result<Self, InvalidContinuation> {
        if text.is_empty() {
            return Err(InvalidContinuation);
        }
        text.split(FIELD_SEPARATOR)
            .map(decode_field)
            .collect::<Result<_, _>>()
            .map(Self)
    }

    pub fn encode(&self) -> String {
        let fields: Vec<String> = self.0.iter().map(|field| encode_field(field)).collect();
        fields.join(&FIELD_SEPARATOR.to_string())
    }

    /// The key fields, refused unless there are exactly `N`: a continuation
    /// of another list is as unreadable as damaged text.
    pub fn fields<const N: usize>(&self) -> Result<[&str; N], InvalidContinuation> {
        let fields: Vec<&str> = self.0.iter().map(String::as_str).collect();
        fields.try_into().map_err(|_| InvalidContinuation)
    }
}

fn encode_field(field: &str) -> String {
    field.bytes().fold(String::new(), |mut hex, byte| {
        // Writing into a `String` cannot fail.
        let _ = write!(hex, "{byte:02x}");
        hex
    })
}

fn decode_field(hex: &str) -> Result<String, InvalidContinuation> {
    let digits = hex.as_bytes();
    if !digits.len().is_multiple_of(2) {
        return Err(InvalidContinuation);
    }
    let bytes = digits
        .chunks(2)
        .map(|pair| Ok(digit_value(pair[0])? << 4 | digit_value(pair[1])?))
        .collect::<Result<Vec<u8>, InvalidContinuation>>()?;
    String::from_utf8(bytes).map_err(|_| InvalidContinuation)
}

fn digit_value(digit: u8) -> Result<u8, InvalidContinuation> {
    char::from(digit)
        .to_digit(16)
        .and_then(|value| u8::try_from(value).ok())
        .ok_or(InvalidContinuation)
}

#[cfg(test)]
#[path = "continuation.tests.rs"]
mod tests;

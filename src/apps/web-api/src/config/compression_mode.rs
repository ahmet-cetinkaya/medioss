//! Whether the server compresses its responses.
//!
//! Re-exported as `crate::config::CompressionMode`.

/// Set with `MEDIOSS_COMPRESSION`. On is the default; an operator whose reverse
/// proxy already compresses can switch it off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CompressionMode {
    #[default]
    On,
    Off,
}

impl CompressionMode {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "on" => Some(Self::On),
            "off" => Some(Self::Off),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "compression_mode.tests.rs"]
mod tests;

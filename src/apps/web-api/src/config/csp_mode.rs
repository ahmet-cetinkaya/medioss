//! How the server applies its Content-Security-Policy.
//!
//! Re-exported as `crate::config::CspMode`.

/// Set with `MEDIOSS_CSP`. Enforced is the default; report-only is the escape
/// hatch for an operator whose proxy or setup trips the policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CspMode {
    #[default]
    Enforced,
    ReportOnly,
    Off,
}

impl CspMode {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "enforced" => Some(Self::Enforced),
            "report-only" => Some(Self::ReportOnly),
            "off" => Some(Self::Off),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "csp_mode.tests.rs"]
mod tests;

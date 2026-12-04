//! Whether API responses carry a `Server-Timing` header.
//!
//! Re-exported as `crate::config::PerfTiming`.

/// Set with `MEDIOSS_PERF_TIMING`. Off by default: the header exists only so a
/// performance run can read the server time of each API call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PerfTiming {
    #[default]
    Off,
    On,
}

impl PerfTiming {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "0" => Some(Self::Off),
            "1" => Some(Self::On),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "perf_timing.tests.rs"]
mod tests;

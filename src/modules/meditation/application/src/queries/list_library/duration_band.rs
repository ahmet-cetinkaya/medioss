/// One of the three fixed length bands of the Library filter. A meditation
/// whose duration is unknown (stored as 0) is in no band.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DurationBand {
    /// Shorter than 10 minutes.
    Under10,
    /// 10 minutes up to and including 20.
    TenToTwenty,
    /// Longer than 20 minutes.
    Over20,
}

const TEN_MINUTES_MS: i64 = 10 * 60 * 1000;
const TWENTY_MINUTES_MS: i64 = 20 * 60 * 1000;

impl DurationBand {
    pub fn contains(self, duration_ms: i64) -> bool {
        if duration_ms <= 0 {
            return false;
        }
        match self {
            Self::Under10 => duration_ms < TEN_MINUTES_MS,
            Self::TenToTwenty => (TEN_MINUTES_MS..=TWENTY_MINUTES_MS).contains(&duration_ms),
            Self::Over20 => duration_ms > TWENTY_MINUTES_MS,
        }
    }
}

#[cfg(test)]
#[path = "duration_band.tests.rs"]
mod tests;

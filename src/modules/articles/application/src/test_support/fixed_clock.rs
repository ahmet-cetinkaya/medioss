use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};

use crate::ports::Clock;

/// A clock that always reads the same instant.
#[derive(Clone)]
pub struct FixedClock(pub DateTime<Utc>);

impl FixedClock {
    /// Noon UTC on `day`, so the UTC day is unambiguous.
    pub fn at_noon_on(day: NaiveDate) -> Self {
        Self(day.and_hms_opt(12, 0, 0).unwrap().and_utc())
    }
}

#[async_trait]
impl Clock for FixedClock {
    async fn now(&self) -> DateTime<Utc> {
        self.0
    }
}

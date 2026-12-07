//! The rule behind every "today's pick": one item per calendar day, the same
//! for everyone all day, walking the list one step per day.

/// Index of today's pick in a list of `count` items sorted by a stable key.
/// `day` is the day number since the common era (`Datelike::num_days_from_ce`),
/// so the pick moves one step each day. `None` when the list is empty.
pub fn daily_index(day: i32, count: usize) -> Option<usize> {
    let count = i64::try_from(count).ok().filter(|count| *count > 0)?;
    usize::try_from(i64::from(day).rem_euclid(count)).ok()
}

#[cfg(test)]
#[path = "daily_pick.tests.rs"]
mod tests;

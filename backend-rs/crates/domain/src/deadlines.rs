//! What a due date means today. Shared by courses and learning-path enrolments.

use chrono::{DateTime, TimeDelta, Utc};

use crate::text_enum;

const URGENT_WITHIN: TimeDelta = TimeDelta::days(3);
const DAY_MICROS: i64 = 86_400_000_000;

text_enum!(DeadlineStatus {
    None = "none",
    Upcoming = "upcoming",
    Urgent = "urgent",
    Overdue = "overdue",
});

pub fn status(due_at: Option<DateTime<Utc>>, now: DateTime<Utc>) -> DeadlineStatus {
    match due_at {
        None => DeadlineStatus::None,
        Some(due) if due <= now => DeadlineStatus::Overdue,
        Some(due) if due - now <= URGENT_WITHIN => DeadlineStatus::Urgent,
        Some(_) => DeadlineStatus::Upcoming,
    }
}

/// Whole days, rounded away from now: one hour left is `1`, one hour late is `-1`.
pub fn days_remaining(due_at: Option<DateTime<Utc>>, now: DateTime<Utc>) -> Option<i64> {
    let left = (due_at? - now).num_microseconds()?;
    let days = left.unsigned_abs().div_ceil(DAY_MICROS as u64) as i64;
    Some(days * left.signum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_and_days_follow_the_due_date() {
        let now = DateTime::from_timestamp(1_800_000_000, 0).unwrap();
        for (hours, expected, days) in [
            (1, DeadlineStatus::Urgent, 1),
            (25, DeadlineStatus::Urgent, 2),
            (72, DeadlineStatus::Urgent, 3),
            (73, DeadlineStatus::Upcoming, 4),
            (0, DeadlineStatus::Overdue, 0),
            (-1, DeadlineStatus::Overdue, -1),
            (-25, DeadlineStatus::Overdue, -2),
        ] {
            let due = Some(now + TimeDelta::hours(hours));
            assert_eq!(status(due, now), expected, "{hours}h");
            assert_eq!(days_remaining(due, now), Some(days), "{hours}h");
        }
        assert_eq!(status(None, now), DeadlineStatus::None);
        assert_eq!(days_remaining(None, now), None);
    }
}

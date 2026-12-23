#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::collections::BTreeSet;

use chrono::{DateTime, NaiveDate, TimeDelta, Utc};
use cyberdyne_domain::activity::{ActivityEvent, ActivityKind, LearnerStats, Streaks};
use uuid::Uuid;

fn day(day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 6, day).unwrap()
}

fn at(moment: &str) -> DateTime<Utc> {
    moment.parse().unwrap()
}

fn event(kind: ActivityKind, day: u32, reference: Option<&str>) -> ActivityEvent {
    let noon = at(&format!("2026-06-{day}T12:00:00Z"));
    ActivityEvent::new(Uuid::from_u128(1), kind, reference.map(str::to_owned), noon)
}

#[test]
fn streaks_count_consecutive_days() {
    for (active, current, longest) in [
        (&[][..], 0, 0),
        (&[15, 16, 17], 3, 3),
        // Today is not over yet.
        (&[15, 16], 2, 2),
        (&[13, 14], 0, 2),
        (&[1, 2, 3, 4, 10, 17], 1, 4),
    ] {
        let active: BTreeSet<_> = active.iter().copied().map(day).collect();
        assert_eq!(Streaks::of(&active, day(17)), Streaks { current, longest });
    }
}

#[test]
fn streaks_cross_months_and_ignore_the_future() {
    let date = |text: &str| text.parse::<NaiveDate>().unwrap();
    let active = BTreeSet::from(["2024-02-28", "2024-02-29", "2024-03-01", "2024-03-05"].map(date));
    let streaks = Streaks::of(&active, date("2024-03-01"));
    assert_eq!((streaks.current, streaks.longest), (3, 3));
}

#[test]
fn concepts_count_once_each() {
    use ActivityKind::{CodeRun, ConceptMastered, SimulationRun};
    let events = [
        event(CodeRun, 16, None),
        event(CodeRun, 17, None),
        event(SimulationRun, 17, None),
        event(ConceptMastered, 17, Some("ohms-law")),
        event(ConceptMastered, 17, Some("ohms-law")),
        event(ConceptMastered, 17, Some("kvl")),
    ];
    let stats = LearnerStats::of(&events, day(17), TimeDelta::zero());
    assert_eq!(
        (
            stats.code_runs,
            stats.simulation_runs,
            stats.concepts_mastered
        ),
        (2, 1, 2)
    );
    assert_eq!(
        (stats.streaks.current, stats.last_active_on),
        (2, Some(day(17)))
    );

    let unnamed = [
        event(ConceptMastered, 17, None),
        event(ConceptMastered, 17, None),
    ];
    assert_eq!(
        LearnerStats::of(&unnamed, day(17), TimeDelta::zero()).concepts_mastered,
        2
    );
}

#[test]
fn days_follow_the_learners_clock() {
    let mut late = event(ActivityKind::LessonViewed, 16, None);
    late.occurred_at = at("2026-06-16T23:30:00Z");
    let stats = |minutes| LearnerStats::of(&[late.clone()], day(17), TimeDelta::minutes(minutes));
    assert_eq!(stats(60).last_active_on, Some(day(17)));
    assert_eq!(stats(0).last_active_on, Some(day(16)));
}

#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use cyberdyne_domain::achievements::{ACHIEVEMENTS, AchievementStatus, LearnerMetrics, evaluate};

fn at(moment: &str) -> DateTime<Utc> {
    moment.parse().unwrap()
}

fn now() -> DateTime<Utc> {
    at("2026-06-17T12:00:00Z")
}

fn status<'a>(statuses: &'a [AchievementStatus], key: &str) -> &'a AchievementStatus {
    let mut statuses = statuses.iter();
    statuses
        .find(|status| status.achievement.key == key)
        .unwrap()
}

#[test]
fn a_new_learner_has_everything_ahead() {
    let (statuses, newly) = evaluate(&LearnerMetrics::default(), &HashMap::new(), now());
    assert!(newly.is_empty());
    assert_eq!(statuses.len(), ACHIEVEMENTS.len());
    assert!(
        statuses
            .iter()
            .all(|s| s.earned_at.is_none() && s.current == 0)
    );
}

#[test]
fn reaching_a_target_earns_the_achievement() {
    let metrics = LearnerMetrics {
        courses_completed: 1,
        quizzes_passed: 1,
        ..LearnerMetrics::default()
    };
    let (statuses, newly) = evaluate(&metrics, &HashMap::new(), now());
    assert_eq!(newly, ["first_course", "first_quiz"]);
    assert_eq!(status(&statuses, "first_course").earned_at, Some(now()));
    let next = status(&statuses, "five_courses");
    assert_eq!((next.earned_at, next.current), (None, 1));
}

#[test]
fn the_first_date_is_kept() {
    let metrics = LearnerMetrics {
        courses_completed: 3,
        ..LearnerMetrics::default()
    };
    let earlier = at("2026-01-01T00:00:00Z");
    let earned = HashMap::from([("first_course".to_owned(), earlier)]);
    let (statuses, newly) = evaluate(&metrics, &earned, now());
    assert!(newly.is_empty());
    assert_eq!(status(&statuses, "first_course").earned_at, Some(earlier));
}

#[test]
fn progress_stops_at_the_target() {
    let metrics = LearnerMetrics {
        courses_completed: 99,
        ..LearnerMetrics::default()
    };
    let (statuses, _) = evaluate(&metrics, &HashMap::new(), now());
    let five = status(&statuses, "five_courses");
    assert_eq!((five.current, five.earned_at), (5, Some(now())));
}

#[test]
fn an_award_no_longer_deserved_is_not_shown() {
    let earned = HashMap::from([("first_course".to_owned(), now())]);
    let (statuses, _) = evaluate(&LearnerMetrics::default(), &earned, now());
    assert_eq!(status(&statuses, "first_course").earned_at, None);
}

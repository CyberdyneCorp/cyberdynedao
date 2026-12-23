//! What learners do day by day, and the study streaks it adds up to.

use std::collections::{BTreeSet, HashSet};

use async_trait::async_trait;
use chrono::{DateTime, Days, NaiveDate, TimeDelta, Utc};
use serde::{Deserialize, Serialize};
use strum::{Display, EnumString};
use uuid::Uuid;

use crate::storage::StorageError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Display, EnumString, Serialize, Deserialize)]
#[strum(serialize_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum ActivityKind {
    LessonViewed,
    CodeRun,
    SimulationRun,
    ConceptMastered,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ActivityEvent {
    pub id: Uuid,
    pub user_id: Uuid,
    pub kind: ActivityKind,
    /// The subject, such as a concept's slug, so that mastering it twice counts once.
    pub reference: Option<String>,
    pub occurred_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct LearnerStats {
    pub streaks: Streaks,
    pub last_active_on: Option<NaiveDate>,
    pub code_runs: usize,
    pub simulation_runs: usize,
    pub concepts_mastered: usize,
}

/// Runs of consecutive active days.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Streaks {
    pub current: usize,
    pub longest: usize,
}

impl ActivityEvent {
    pub fn new(
        user_id: Uuid,
        kind: ActivityKind,
        reference: Option<String>,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            user_id,
            kind,
            reference,
            occurred_at: now,
        }
    }
}

impl Streaks {
    /// The current streak survives a day without activity until that day is over.
    pub fn of(active: &BTreeSet<NaiveDate>, today: NaiveDate) -> Self {
        let mut streaks = Self::default();
        let (mut run, mut previous) = (0, None);
        for &day in active {
            let follows = previous.is_some_and(|previous| next(previous) == Some(day));
            run = if follows { run + 1 } else { 1 };
            streaks.longest = streaks.longest.max(run);
            if day == today || next(day) == Some(today) {
                streaks.current = run;
            }
            previous = Some(day);
        }
        streaks
    }
}

fn next(day: NaiveDate) -> Option<NaiveDate> {
    day.checked_add_days(Days::new(1))
}

/// The calendar day for someone whose clock is `offset` ahead of UTC.
pub fn local_day(moment: DateTime<Utc>, offset: TimeDelta) -> NaiveDate {
    (moment + offset).date_naive()
}

impl LearnerStats {
    pub fn of(events: &[ActivityEvent], today: NaiveDate, offset: TimeDelta) -> Self {
        let count = |kind| events.iter().filter(|event| event.kind == kind).count();
        let days = events
            .iter()
            .map(|event| local_day(event.occurred_at, offset));
        let days: BTreeSet<_> = days.collect();
        let mastered = events
            .iter()
            .filter(|event| event.kind == ActivityKind::ConceptMastered);
        // Without a subject, each counts.
        let (named, unnamed): (Vec<_>, Vec<_>) = mastered
            .map(|event| event.reference.as_deref())
            .partition(Option::is_some);
        let named: HashSet<_> = named.into_iter().collect();
        Self {
            streaks: Streaks::of(&days, today),
            last_active_on: days.last().copied(),
            code_runs: count(ActivityKind::CodeRun),
            simulation_runs: count(ActivityKind::SimulationRun),
            concepts_mastered: named.len() + unnamed.len(),
        }
    }
}

#[async_trait]
pub trait ActivityRepository: Send + Sync {
    async fn record(&self, event: &ActivityEvent) -> Result<(), StorageError>;
    async fn of_learner(&self, user_id: Uuid) -> Result<Vec<ActivityEvent>, StorageError>;
}

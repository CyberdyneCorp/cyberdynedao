//! Which courses a learner should take next, decided by rules alone.

use std::cmp::Ordering;

use async_trait::async_trait;
use strum::{Display, EnumString};
use uuid::Uuid;

use crate::analytics::LearnerCounts;
use crate::storage::StorageError;

const MAX_COURSES: usize = 3;

/// From the easiest to the hardest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Display, EnumString)]
pub enum Level {
    Beginner,
    Intermediate,
    Advanced,
}

/// A published course.
#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    pub slug: String,
    pub title: String,
    pub level: Level,
    pub is_mandatory: bool,
    pub sort_order: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Recommendation {
    pub slug: String,
    pub title: String,
    pub level: Level,
    pub reason: &'static str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Recommendations {
    /// A few encouraging words about the courses.
    pub summary: String,
    pub courses: Vec<Recommendation>,
}

/// What a recommendation is based on.
#[derive(Debug, Clone, Default)]
pub struct Situation {
    pub learner: LearnerCounts,
    /// In catalogue order.
    pub courses: Vec<Candidate>,
}

impl Level {
    fn suiting(learner: &LearnerCounts) -> Self {
        if learner.certificates > 0 || learner.completed_paths > 0 {
            Self::Advanced
        } else if learner.completed_modules > 0 || learner.quizzes_passed > 0 {
            Self::Intermediate
        } else {
            Self::Beginner
        }
    }
}

impl Situation {
    /// Mandatory courses first, then the closest to the learner's level, the easier of two.
    pub fn shortlist(mut self) -> Vec<Recommendation> {
        let target = Level::suiting(&self.learner);
        self.courses.sort_by_key(|course| {
            let distance = (course.level as i32).abs_diff(target as i32);
            let is_optional = !course.is_mandatory;
            (is_optional, distance, course.level, course.sort_order)
        });
        let courses = self.courses.into_iter().take(MAX_COURSES);
        courses
            .map(|course| Recommendation {
                reason: reason(&course, target),
                slug: course.slug,
                title: course.title,
                level: course.level,
            })
            .collect()
    }
}

fn reason(course: &Candidate, target: Level) -> &'static str {
    if course.is_mandatory {
        return "Required course";
    }
    match course.level.cmp(&target) {
        Ordering::Equal => "Matches your current level",
        Ordering::Less => "A solid refresher at a level you have covered",
        Ordering::Greater => "A step up to stretch your skills",
    }
}

#[async_trait]
pub trait SituationReader: Send + Sync {
    /// Keeps nothing open afterwards: a model that takes its time is asked next.
    async fn situation(&self, user_id: Uuid) -> Result<Situation, StorageError>;
}

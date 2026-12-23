use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::CourseError;
use crate::storage::StorageError;

const COMPLETE: i32 = 100;

/// What tracking progress needs to know of a course: its lessons' names, in order.
#[derive(Debug, Clone, PartialEq)]
pub struct CourseOutline {
    pub id: Uuid,
    pub slug: String,
    pub lessons: Vec<LessonName>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LessonName {
    pub id: Uuid,
    pub title: String,
}

/// `completed_at` is set exactly while `percent` is 100.
#[derive(Debug, Clone, PartialEq)]
pub struct LessonProgress {
    pub id: Uuid,
    pub user_id: Uuid,
    pub course_id: Uuid,
    pub lesson_id: Uuid,
    pub percent: i32,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

impl LessonProgress {
    pub fn new(
        user_id: Uuid,
        course_id: Uuid,
        lesson_id: Uuid,
        percent: i32,
        now: DateTime<Utc>,
    ) -> Result<Self, CourseError> {
        let mut progress = Self {
            id: Uuid::new_v4(),
            user_id,
            course_id,
            lesson_id,
            percent: 0,
            started_at: now,
            completed_at: None,
            updated_at: Some(now),
        };
        progress.update(percent, now)?;
        Ok(progress)
    }

    pub fn update(&mut self, percent: i32, now: DateTime<Utc>) -> Result<(), CourseError> {
        if !(0..=COMPLETE).contains(&percent) {
            return Err(CourseError::ProgressOutOfRange(percent));
        }
        self.percent = percent;
        self.updated_at = Some(now);
        self.completed_at = (percent == COMPLETE).then(|| self.completed_at.unwrap_or(now));
        Ok(())
    }

    pub fn is_completed(&self) -> bool {
        self.percent == COMPLETE && self.completed_at.is_some()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LessonStanding {
    pub lesson: LessonName,
    pub percent: i32,
    pub completed: bool,
}

/// How far a learner is through a course.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Completion {
    pub total: i64,
    pub completed: i64,
}

impl Completion {
    /// Halves round to the even number.
    pub fn percent(self) -> i64 {
        if self.total == 0 {
            return 0;
        }
        (self.completed as f64 / self.total as f64 * 100.0).round_ties_even() as i64
    }

    /// A course without lessons is never complete.
    pub fn is_complete(self) -> bool {
        self.total > 0 && self.completed == self.total
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CourseProgress {
    pub course_id: Uuid,
    pub slug: String,
    pub completion: Completion,
    pub lessons: Vec<LessonStanding>,
}

impl CourseProgress {
    pub fn new(course: CourseOutline, rows: &[LessonProgress]) -> Self {
        let standing = |lesson: LessonName| {
            let row = rows.iter().find(|row| row.lesson_id == lesson.id);
            LessonStanding {
                percent: row.map_or(0, |row| row.percent),
                completed: row.is_some_and(LessonProgress::is_completed),
                lesson,
            }
        };
        let lessons: Vec<_> = course.lessons.into_iter().map(standing).collect();
        let completed = lessons.iter().filter(|lesson| lesson.completed).count();
        Self {
            course_id: course.id,
            slug: course.slug,
            completion: Completion {
                total: lessons.len() as i64,
                completed: completed as i64,
            },
            lessons,
        }
    }
}

/// One line of a learner's overview.
#[derive(Debug, Clone, PartialEq)]
pub struct StartedCourse {
    pub slug: String,
    pub completion: Completion,
}

#[async_trait]
pub trait CourseProgressRepository: Send + Sync {
    /// Published courses only.
    async fn outline(&self, slug: &str) -> Result<CourseOutline, CourseError>;
    /// The course a lesson belongs to, published or not.
    async fn outline_of_lesson(
        &self,
        lesson_id: Uuid,
    ) -> Result<Option<CourseOutline>, StorageError>;
    async fn for_course(
        &self,
        user_id: Uuid,
        course_id: Uuid,
    ) -> Result<Vec<LessonProgress>, StorageError>;
    /// Published courses with at least one completed lesson, in catalogue order.
    async fn started(&self, user_id: Uuid) -> Result<Vec<StartedCourse>, StorageError>;
    async fn save(&self, progress: &LessonProgress) -> Result<(), StorageError>;
}

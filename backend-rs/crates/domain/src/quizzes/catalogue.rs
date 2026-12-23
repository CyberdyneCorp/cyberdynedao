//! Browsing quizzes across published courses.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::storage::StorageError;

#[derive(Debug, Clone, PartialEq)]
pub struct LastAttempt {
    pub score: i32,
    pub passed: bool,
    pub attempt_number: i32,
    pub submitted_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct QuizSummary {
    pub quiz_id: Uuid,
    pub lesson_id: Uuid,
    pub lesson_title: String,
    pub course_slug: String,
    pub course_title: String,
    pub category_slug: Option<String>,
    pub passing_score: i32,
    pub question_count: i64,
    /// The learner's own.
    pub last_attempt: Option<LastAttempt>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuizFilter {
    pub course_slug: Option<String>,
    pub category_slug: Option<String>,
    /// Only quizzes the learner has taken, latest submission first instead of by course.
    pub attempted: bool,
    pub cursor: Option<String>,
    pub limit: i64,
}

#[derive(Debug, Default)]
pub struct QuizPage {
    pub items: Vec<QuizSummary>,
    /// Opaque; continues after the last item.
    pub next_cursor: Option<String>,
}

#[async_trait]
pub trait QuizCatalogue: Send + Sync {
    async fn list(&self, user_id: Uuid, filter: QuizFilter) -> Result<QuizPage, StorageError>;
}

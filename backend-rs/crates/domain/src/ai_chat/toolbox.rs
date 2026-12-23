//! What the assistants' tools read and write. Each port method is a complete operation: a turn
//! can last minutes, so nothing may stay open between two tool calls.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::analytics::LearnerCounts;
use crate::blog::Post;
use crate::content::Project;
use crate::course_demand::CourseRequest;
use crate::courses::{Course, CourseLevel, CourseProgress, CourseSummary, StartedCourse};
use crate::leads::Ask;
use crate::learning::{Certificate, Enrollment, LearningModule, LearningPath, ModuleProgress};
use crate::lesson_notes::LessonNotePage;
use crate::marketplace::Product;
use crate::notebook::{Flashcard, Note, NoteKind};
use crate::quizzes::Quiz;
use crate::storage::StorageError;

/// Content anyone may read, in English.
#[async_trait]
pub trait CatalogReader: Send + Sync {
    async fn projects(&self) -> Result<Vec<Project>, StorageError>;
    async fn module(&self, slug: &str) -> Result<Option<LearningModule>, StorageError>;
    async fn paths(&self) -> Result<Vec<LearningPath>, StorageError>;
    async fn product(&self, slug: &str) -> Result<Option<Product>, StorageError>;
    /// Published courses, of one level or all.
    async fn courses(&self, level: Option<CourseLevel>)
    -> Result<Vec<CourseSummary>, StorageError>;
    async fn course(&self, slug: &str) -> Result<Option<Course>, StorageError>;
    async fn quiz(&self, lesson_id: Uuid) -> Result<Option<Quiz>, StorageError>;
    /// The ten newest published posts, and how many the category has. The tag only filters
    /// those ten.
    async fn blog_posts(
        &self,
        category: Option<&str>,
        tag: Option<&str>,
    ) -> Result<(Vec<Post>, i64), StorageError>;
    async fn blog_post(&self, slug: &str) -> Result<Option<Post>, StorageError>;
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NotebookFilter {
    pub kind: Option<NoteKind>,
    pub query: Option<String>,
    /// Only notes whose review date has passed.
    pub due: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct NotebookPage {
    /// Each with its flashcards, oldest first.
    pub notes: Vec<(Note, Vec<Flashcard>)>,
    pub next_cursor: Option<String>,
}

/// One learner's own records.
#[async_trait]
pub trait LearnerRecords: Send + Sync {
    /// Keeps an enrollment that already exists. `None` without such a path.
    async fn enroll(
        &self,
        user_id: Uuid,
        path_slug: &str,
    ) -> Result<Option<Enrollment>, StorageError>;
    /// Newest first.
    async fn enrollments(&self, user_id: Uuid) -> Result<Vec<Enrollment>, StorageError>;
    /// Certificates of the paths the learner is enrolled in.
    async fn certificates(&self, user_id: Uuid) -> Result<Vec<Certificate>, StorageError>;
    /// What the learner reported, whatever the progress through the courses of a module.
    async fn module_progress(&self, user_id: Uuid) -> Result<Vec<ModuleProgress>, StorageError>;
    async fn report_progress(
        &self,
        user_id: Uuid,
        module_slug: &str,
        percent: i32,
    ) -> Result<(), StorageError>;
    /// A path, and every module there is.
    async fn path(
        &self,
        path_slug: &str,
    ) -> Result<Option<(LearningPath, Vec<LearningModule>)>, StorageError>;
    /// `None` unless the course is published.
    async fn course_progress(
        &self,
        user_id: Uuid,
        slug: &str,
    ) -> Result<Option<CourseProgress>, StorageError>;
    /// Published courses with a completed lesson.
    async fn started_courses(&self, user_id: Uuid) -> Result<Vec<StartedCourse>, StorageError>;
    async fn counts(&self, user_id: Uuid) -> Result<LearnerCounts, StorageError>;
    /// The fifty newest.
    async fn lesson_notes(
        &self,
        user_id: Uuid,
        course_slug: Option<&str>,
    ) -> Result<LessonNotePage, StorageError>;
    /// The twenty newest.
    async fn notebook(
        &self,
        user_id: Uuid,
        filter: NotebookFilter,
        now: DateTime<Utc>,
    ) -> Result<NotebookPage, StorageError>;
}

/// An error message for the model.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct ToolFailure(pub String);

/// Hands a visitor over to people: records the ask, and tells the team.
#[async_trait]
pub trait HandoffDesk: Send + Sync {
    async fn submit(&self, ask: &Ask) -> Result<(), StorageError>;
}

/// Records topics learners asked about and no course covers.
#[async_trait]
pub trait DemandRegistry: Send + Sync {
    async fn record(&self, request: &CourseRequest) -> Result<(), StorageError>;
}

impl From<StorageError> for ToolFailure {
    fn from(error: StorageError) -> Self {
        Self(error.to_string())
    }
}

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cyberdyne_application::learning;
use cyberdyne_domain::ai_chat::toolbox::{LearnerRecords, NotebookFilter, NotebookPage};
use cyberdyne_domain::analytics::{AnalyticsRepository, LearnerCounts};
use cyberdyne_domain::courses::{
    CourseError, CourseProgress, CourseProgressRepository, StartedCourse,
};
use cyberdyne_domain::learning::{
    CatalogueRepository, Certificate, Enrollment, LearnerRepository, LearningError, LearningModule,
    LearningPath, ModuleProgress,
};
use cyberdyne_domain::lesson_notes::{LessonNoteFilter, LessonNotePage, LessonNoteRepository};
use cyberdyne_domain::notebook::{NoteFilter, NotebookRepository};
use cyberdyne_domain::storage::StorageError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::database::UnitOfWork;
use crate::persistence::analytics::PgAnalyticsRepository;
use crate::persistence::courses::PgCourseProgressRepository;
use crate::persistence::learning::{PgCatalogueRepository, PgLearnerRepository};
use crate::persistence::lesson_notes::PgLessonNoteRepository;
use crate::persistence::notebook::PgNotebookRepository;

const LESSON_NOTES_PAGE: i64 = 50;
const NOTEBOOK_PAGE: i64 = 20;

/// One learner's own records.
pub struct PgLearnerRecords(pub PgPool);

/// `None` for a path that does not exist.
fn existing<T>(found: Result<T, LearningError>) -> Result<Option<T>, StorageError> {
    match found {
        Ok(found) => Ok(Some(found)),
        Err(LearningError::NotFound { .. }) => Ok(None),
        Err(error) => Err(StorageError::new(error)),
    }
}

impl PgLearnerRecords {
    fn work(&self) -> UnitOfWork {
        UnitOfWork::new(self.0.clone())
    }
}

#[async_trait]
impl LearnerRecords for PgLearnerRecords {
    async fn enroll(
        &self,
        user_id: Uuid,
        path_slug: &str,
    ) -> Result<Option<Enrollment>, StorageError> {
        let work = self.work();
        let catalogue = PgCatalogueRepository(work.clone());
        let learners = PgLearnerRepository(work.clone());
        let enrollment = learning::enroll(&catalogue, &learners, user_id, path_slug).await;
        let enrollment = existing(enrollment)?;
        work.commit().await.map_err(StorageError::new)?;
        Ok(enrollment)
    }

    async fn enrollments(&self, user_id: Uuid) -> Result<Vec<Enrollment>, StorageError> {
        PgLearnerRepository(self.work()).enrollments(user_id).await
    }

    async fn certificates(&self, user_id: Uuid) -> Result<Vec<Certificate>, StorageError> {
        PgLearnerRepository(self.work()).certificates(user_id).await
    }

    async fn module_progress(&self, user_id: Uuid) -> Result<Vec<ModuleProgress>, StorageError> {
        PgLearnerRepository(self.work()).progress(user_id).await
    }

    async fn report_progress(
        &self,
        user_id: Uuid,
        module_slug: &str,
        percent: i32,
    ) -> Result<(), StorageError> {
        let work = self.work();
        let learners = PgLearnerRepository(work.clone());
        let reported = learning::report_progress(&learners, user_id, module_slug, percent).await;
        reported.map_err(StorageError::new)?;
        work.commit().await.map_err(StorageError::new)
    }

    async fn path(
        &self,
        path_slug: &str,
    ) -> Result<Option<(LearningPath, Vec<LearningModule>)>, StorageError> {
        let catalogue = PgCatalogueRepository(self.work());
        let Some(path) = existing(catalogue.path(path_slug).await)? else {
            return Ok(None);
        };
        Ok(Some((path, catalogue.modules("en").await?)))
    }

    async fn course_progress(
        &self,
        user_id: Uuid,
        slug: &str,
    ) -> Result<Option<CourseProgress>, StorageError> {
        let progress = PgCourseProgressRepository(self.work());
        let outline = match progress.outline(slug).await {
            Ok(outline) => outline,
            Err(CourseError::NotFound(_)) => return Ok(None),
            Err(error) => return Err(StorageError::new(error)),
        };
        let rows = progress.for_course(user_id, outline.id).await?;
        Ok(Some(CourseProgress::new(outline, &rows)))
    }

    async fn started_courses(&self, user_id: Uuid) -> Result<Vec<StartedCourse>, StorageError> {
        let progress = PgCourseProgressRepository(self.work());
        progress.started(user_id).await
    }

    async fn counts(&self, user_id: Uuid) -> Result<LearnerCounts, StorageError> {
        PgAnalyticsRepository(self.work()).learner(user_id).await
    }

    async fn lesson_notes(
        &self,
        user_id: Uuid,
        course_slug: Option<&str>,
    ) -> Result<LessonNotePage, StorageError> {
        let filter = LessonNoteFilter {
            course_slug: course_slug.map(str::to_owned),
            cursor: None,
            limit: LESSON_NOTES_PAGE,
        };
        let notes = PgLessonNoteRepository(self.work());
        notes.list(user_id, filter).await.map_err(StorageError::new)
    }

    async fn notebook(
        &self,
        user_id: Uuid,
        filter: NotebookFilter,
        now: DateTime<Utc>,
    ) -> Result<NotebookPage, StorageError> {
        let notebook = PgNotebookRepository(self.work());
        let filter = NoteFilter {
            kind: filter.kind,
            query: filter.query,
            due_by: filter.due.then_some(now),
            cursor: None,
            limit: NOTEBOOK_PAGE,
        };
        let page = notebook.list(user_id, filter).await;
        let page = page.map_err(StorageError::new)?;
        let mut notes = Vec::with_capacity(page.items.len());
        for note in page.items {
            let flashcards = notebook.list_flashcards(user_id, note.id).await;
            notes.push((note, flashcards.map_err(StorageError::new)?));
        }
        Ok(NotebookPage {
            notes,
            next_cursor: page.next_cursor,
        })
    }
}

//! Notes a learner attaches to a lesson, optionally quoting it.
//!
//! The app keeps them on the device and syncs them here under ids of its own, so syncing twice
//! changes nothing. They are private: someone else's note is reported as missing.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::storage::StorageError;

const MAX_COURSE_SLUG: usize = 128;
const MAX_LESSON_ID: usize = 128;
const MAX_QUOTE: usize = 4000;
const MAX_BODY: usize = 10000;

#[derive(Debug, Clone, PartialEq)]
pub struct LessonNote {
    pub id: Uuid,
    pub user_id: Uuid,
    pub course_slug: String,
    pub lesson_id: String,
    pub quote: Option<String>,
    pub body: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Default)]
pub struct LessonNoteDraft {
    /// Chosen by the app; one is made when absent.
    pub id: Option<Uuid>,
    pub course_slug: String,
    pub lesson_id: String,
    pub quote: Option<String>,
    pub body: String,
}

/// Absent fields stay as they are.
#[derive(Debug, Clone, Default)]
pub struct LessonNoteChanges {
    pub body: Option<String>,
    /// `Some(None)` removes the quote.
    pub quote: Option<Option<String>>,
}

#[derive(Debug, Default)]
pub struct LessonNotePage {
    pub items: Vec<LessonNote>,
    /// Opaque; continues after the last item.
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct LessonNoteFilter {
    pub course_slug: Option<String>,
    pub cursor: Option<String>,
    pub limit: i64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Synced {
    Created,
    Updated,
}

#[derive(Debug, thiserror::Error)]
pub enum LessonNoteError {
    #[error("note {0} not found")]
    NotFound(Uuid),
    /// The id a client chose belongs to another user's note.
    #[error("note id {0} is already in use")]
    IdTaken(Uuid),
    #[error("{0}")]
    Invalid(String),
    #[error(transparent)]
    Storage(#[from] StorageError),
}

impl LessonNote {
    pub fn new(
        user_id: Uuid,
        draft: LessonNoteDraft,
        now: DateTime<Utc>,
    ) -> Result<Self, LessonNoteError> {
        let note = Self {
            id: draft.id.unwrap_or_else(Uuid::new_v4),
            user_id,
            course_slug: draft.course_slug.trim().to_owned(),
            lesson_id: draft.lesson_id.trim().to_owned(),
            quote: tidy_quote(draft.quote),
            body: draft.body.trim().to_owned(),
            created_at: now,
            updated_at: Some(now),
        };
        note.validate()?;
        Ok(note)
    }

    pub fn change(
        &mut self,
        changes: LessonNoteChanges,
        now: DateTime<Utc>,
    ) -> Result<(), LessonNoteError> {
        if let Some(body) = changes.body {
            self.body = body.trim().to_owned();
        }
        if let Some(quote) = changes.quote {
            self.quote = tidy_quote(quote);
        }
        self.updated_at = Some(now);
        self.validate()
    }

    fn validate(&self) -> Result<(), LessonNoteError> {
        for (name, text, max) in [
            ("courseSlug", &self.course_slug, MAX_COURSE_SLUG),
            ("lessonId", &self.lesson_id, MAX_LESSON_ID),
            ("body", &self.body, MAX_BODY),
        ] {
            if !(1..=max).contains(&text.chars().count()) {
                let problem = format!("{name} must be 1..{max} chars");
                return Err(LessonNoteError::Invalid(problem));
            }
        }
        let quote = self.quote.as_deref().unwrap_or_default();
        if quote.chars().count() > MAX_QUOTE {
            let problem = format!("quote must be at most {MAX_QUOTE} chars");
            return Err(LessonNoteError::Invalid(problem));
        }
        Ok(())
    }
}

fn tidy_quote(quote: Option<String>) -> Option<String> {
    quote
        .filter(|quote| !quote.is_empty())
        .map(|quote| quote.trim().to_owned())
}

/// Notes of `user_id`; anyone else's are missing.
#[async_trait]
pub trait LessonNoteRepository: Send + Sync {
    /// Adds the note, or replaces the user's note with the same id, keeping its creation time.
    /// Fails without changes when the id is someone else's.
    async fn sync(&self, note: &LessonNote) -> Result<Synced, LessonNoteError>;
    async fn get(&self, user_id: Uuid, id: Uuid) -> Result<LessonNote, LessonNoteError>;
    /// Newest first.
    async fn list_for_lesson(
        &self,
        user_id: Uuid,
        lesson_id: &str,
    ) -> Result<Vec<LessonNote>, LessonNoteError>;
    /// Newest first.
    async fn list(
        &self,
        user_id: Uuid,
        filter: LessonNoteFilter,
    ) -> Result<LessonNotePage, LessonNoteError>;
    async fn update(&self, note: &LessonNote) -> Result<(), LessonNoteError>;
    async fn delete(&self, user_id: Uuid, id: Uuid) -> Result<(), LessonNoteError>;
}

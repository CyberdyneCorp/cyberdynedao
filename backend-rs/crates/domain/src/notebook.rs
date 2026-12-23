//! The learner's notebook: saved notes, flashcards made from them, and a review schedule.
//!
//! Everything here is private to one person, so every operation names whose it is, and someone
//! else's note is reported as missing.

use async_trait::async_trait;
use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use strum::{Display, EnumIter, EnumString, IntoEnumIterator};
use uuid::Uuid;

use crate::storage::StorageError;
use crate::text::quoted;

const MAX_TITLE: usize = 200;
const MAX_FLASHCARD: usize = 2000;
const MAX_INTERVAL_DAYS: i32 = 365;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Display, EnumIter, EnumString, Serialize, Deserialize,
)]
#[strum(serialize_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum NoteKind {
    Lesson,
    Lab,
    Code,
    Simulation,
    Theory,
    Problem,
}

impl NoteKind {
    /// Reads a type a client named.
    pub fn known(name: &str) -> Result<Self, NotebookError> {
        name.parse().map_err(|_| {
            let known: Vec<String> = Self::iter().map(|kind| kind.to_string()).collect();
            let (name, known) = (quoted(name), known.join(", "));
            NotebookError::Invalid(format!(
                "unknown note type {name}; expected one of: {known}"
            ))
        })
    }
}

/// What the learner writes, or saves from the Lab.
#[derive(Debug, Clone, PartialEq)]
pub struct NoteContent {
    pub title: String,
    pub kind: NoteKind,
    /// Markdown.
    pub body: String,
    pub course_slug: Option<String>,
    pub lesson_id: Option<Uuid>,
    pub code: Option<String>,
    pub language: Option<String>,
    /// A JSON object, as the Lab produced it.
    pub run_result: Option<Value>,
    pub plot_refs: Vec<String>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReviewSchedule {
    pub reviewed_at: Option<DateTime<Utc>>,
    pub next_review_at: Option<DateTime<Utc>>,
    /// Zero until the first review.
    pub interval_days: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Note {
    pub id: Uuid,
    pub user_id: Uuid,
    pub content: NoteContent,
    pub review: ReviewSchedule,
    pub ai_summary: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Default)]
pub struct NotePage {
    pub items: Vec<Note>,
    /// Opaque; continues after the last item.
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct NoteFilter {
    pub kind: Option<NoteKind>,
    /// Case-insensitive substring of the title or body.
    pub query: Option<String>,
    /// Only notes whose next review is at or before this moment.
    pub due_by: Option<DateTime<Utc>>,
    pub cursor: Option<String>,
    pub limit: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Flashcard {
    pub id: Uuid,
    pub note_id: Uuid,
    pub question: String,
    pub answer: String,
    pub created_at: DateTime<Utc>,
}

/// How well the learner recalled a note.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Recall {
    Again,
    Hard,
    Good,
    Easy,
}

#[derive(Debug, thiserror::Error)]
pub enum NotebookError {
    #[error("note {0} not found")]
    NoteNotFound(Uuid),
    #[error("flashcard {0} not found")]
    FlashcardNotFound(Uuid),
    #[error("{0}")]
    Invalid(String),
    #[error(transparent)]
    Storage(#[from] StorageError),
}

impl NoteContent {
    fn checked(mut self) -> Result<Self, NotebookError> {
        self.title = self.title.trim().to_owned();
        within(&self.title, MAX_TITLE, "title")?;
        Ok(self)
    }
}

impl Note {
    pub fn new(
        user_id: Uuid,
        content: NoteContent,
        now: DateTime<Utc>,
    ) -> Result<Self, NotebookError> {
        Ok(Self {
            id: Uuid::new_v4(),
            user_id,
            content: content.checked()?,
            review: ReviewSchedule::default(),
            ai_summary: None,
            created_at: now,
            updated_at: Some(now),
        })
    }

    pub fn rewrite(
        &mut self,
        content: NoteContent,
        now: DateTime<Utc>,
    ) -> Result<(), NotebookError> {
        self.content = content.checked()?;
        self.updated_at = Some(now);
        Ok(())
    }

    pub fn record_review(&mut self, recall: Recall, now: DateTime<Utc>) {
        let interval_days = next_interval_days(self.review.interval_days, recall);
        self.review = ReviewSchedule {
            reviewed_at: Some(now),
            next_review_at: Some(now + TimeDelta::days(interval_days.into())),
            interval_days,
        };
        self.updated_at = Some(now);
    }
}

impl Flashcard {
    pub fn new(
        note_id: Uuid,
        question: &str,
        answer: &str,
        now: DateTime<Utc>,
    ) -> Result<Self, NotebookError> {
        let (question, answer) = (question.trim(), answer.trim());
        within(question, MAX_FLASHCARD, "question")?;
        within(answer, MAX_FLASHCARD, "answer")?;
        Ok(Self {
            id: Uuid::new_v4(),
            note_id,
            question: question.to_owned(),
            answer: answer.to_owned(),
            created_at: now,
        })
    }
}

fn within(text: &str, max: usize, name: &str) -> Result<(), NotebookError> {
    if (1..=max).contains(&text.chars().count()) {
        return Ok(());
    }
    Err(NotebookError::Invalid(format!(
        "{name} must be 1..{max} chars"
    )))
}

/// A forgotten note starts over at one day; otherwise the interval grows, up to a year.
pub fn next_interval_days(previous: i32, recall: Recall) -> i32 {
    let (first, factor) = match recall {
        Recall::Again => return 1,
        Recall::Hard => (1, 1.2),
        Recall::Good => (2, 2.0),
        Recall::Easy => (4, 2.5),
    };
    if previous <= 0 {
        return first;
    }
    let grown = (f64::from(previous) * factor).round_ties_even() as i32;
    grown.max(previous.saturating_add(1)).min(MAX_INTERVAL_DAYS)
}

/// Notes and flashcards of `user_id`; anyone else's are missing.
#[async_trait]
pub trait NotebookRepository: Send + Sync {
    async fn add(&self, note: &Note) -> Result<(), NotebookError>;
    async fn get(&self, user_id: Uuid, id: Uuid) -> Result<Note, NotebookError>;
    /// Newest first.
    async fn list(&self, user_id: Uuid, filter: NoteFilter) -> Result<NotePage, NotebookError>;
    /// Stores the content and the review schedule.
    async fn update(&self, note: &Note) -> Result<(), NotebookError>;
    /// Changes nothing else, so edits made while the summary was being written survive.
    async fn set_summary(
        &self,
        user_id: Uuid,
        id: Uuid,
        summary: &str,
    ) -> Result<Note, NotebookError>;
    async fn delete(&self, user_id: Uuid, id: Uuid) -> Result<(), NotebookError>;

    /// The cards all belong to `note_id`. Stores all or none.
    async fn add_flashcards(
        &self,
        user_id: Uuid,
        note_id: Uuid,
        cards: &[Flashcard],
    ) -> Result<(), NotebookError>;
    /// Oldest first; empty also when the note is missing.
    async fn list_flashcards(
        &self,
        user_id: Uuid,
        note_id: Uuid,
    ) -> Result<Vec<Flashcard>, NotebookError>;
    async fn delete_flashcard(
        &self,
        user_id: Uuid,
        note_id: Uuid,
        id: Uuid,
    ) -> Result<(), NotebookError>;
}

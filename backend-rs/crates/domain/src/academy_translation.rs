//! Machine translation of courses, their lessons and their quizzes, and the queue of courses
//! waiting for it.

pub mod markdown;

use std::fmt;

use async_trait::async_trait;
use strum::{Display, EnumString};
use uuid::Uuid;

use crate::ai_chat::llm::ProviderError;
use crate::storage::StorageError;
use crate::text::{head, is_python_space};

/// A job that failed this often waits for an editor to ask again.
pub const MAX_ATTEMPTS: i32 = 5;

/// Failures named one by one in a job's error; the rest are counted.
const MAX_NAMED_FAILURES: usize = 5;
const LABEL_CHARS: usize = 80;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Display, EnumString)]
#[strum(serialize_all = "lowercase")]
pub enum PassageKind {
    Course,
    Lesson,
    Question,
    Option,
}

/// The English text of one course, lesson, question or answer option.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passage {
    pub kind: PassageKind,
    pub id: Uuid,
    /// The title, the question, or the whole text of an option.
    pub title: String,
    /// The description, the lesson in Markdown, or the explanation. Options have none.
    pub body: Option<String>,
    /// Digest of the [`Passage::source`] its current translation was made from.
    pub translated_from: Option<String>,
}

impl Passage {
    /// What a translation depends on. Stored digests were made from exactly this form.
    pub fn source(&self) -> String {
        match self.kind {
            PassageKind::Option => self.title.clone(),
            _ => format!("{}\0{}", self.title, self.body.as_deref().unwrap_or("")),
        }
    }

    /// Names the passage on one short line.
    pub fn label(&self) -> String {
        let words = self.title.split(is_python_space);
        let words: Vec<_> = words.filter(|word| !word.is_empty()).collect();
        let line = words.join(" ");
        let short = head(&line, LABEL_CHARS);
        if short.len() < line.len() {
            format!("{short}…")
        } else {
            line
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Translation {
    pub kind: PassageKind,
    pub id: Uuid,
    pub language: String,
    pub title: String,
    pub body: Option<String>,
    pub source_hash: String,
}

/// A passage left in English until the next attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub kind: PassageKind,
    pub id: Uuid,
    pub label: String,
    pub error: String,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            kind,
            id,
            label,
            error,
        } = self;
        write!(f, "{kind} \"{label}\" ({id}): {error}")
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    pub translated: usize,
    /// Unchanged since they were last translated.
    pub skipped: usize,
    pub failures: Vec<Failure>,
}

impl Report {
    pub fn merge(&mut self, other: Self) {
        self.translated += other.translated;
        self.skipped += other.skipped;
        self.failures.extend(other.failures);
    }

    /// Tells editors which passages broke and why; `None` when none did.
    pub fn problem(&self) -> Option<String> {
        if self.failures.is_empty() {
            return None;
        }
        let failed = self.failures.len();
        let named = self.failures.iter().take(MAX_NAMED_FAILURES);
        let mut parts: Vec<_> = named.map(Failure::to_string).collect();
        if failed > MAX_NAMED_FAILURES {
            parts.push(format!("… and {} more", failed - MAX_NAMED_FAILURES));
        }
        let parts = parts.join("; ");
        Some(format!("{failed} field(s) failed to translate: {parts}"))
    }
}

/// Stops the work on a course; nothing of it is stored.
#[derive(Debug, thiserror::Error)]
pub enum TranslationError {
    #[error("{0}")]
    CourseNotFound(String),
    #[error(transparent)]
    Provider(#[from] ProviderError),
    #[error(transparent)]
    Storage(#[from] StorageError),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CourseRef {
    pub id: Uuid,
    pub slug: String,
}

/// Every method is a transaction of its own, so that none is open while a model is thinking.
#[async_trait]
pub trait AcademyTranslations: Send + Sync {
    /// Drafts included, in catalogue order.
    async fn courses(&self) -> Result<Vec<CourseRef>, StorageError>;
    async fn find_course(&self, slug: &str) -> Result<Option<CourseRef>, StorageError>;
    /// The course, its lessons in order, then their quizzes: each question before its options.
    async fn passages(&self, course: Uuid, language: &str) -> Result<Vec<Passage>, StorageError>;
    /// Stores all or nothing, replacing earlier translations of the same passages.
    async fn save(&self, translations: &[Translation]) -> Result<(), StorageError>;
}

/// A course being translated into one language by the worker that claimed it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimedJob {
    pub id: Uuid,
    pub course_slug: String,
    pub language: String,
    /// Failures so far.
    pub attempts: i32,
}

/// Shared by the workers of every replica. Every method is a transaction of its own.
#[async_trait]
pub trait TranslationQueue: Send + Sync {
    /// The job waiting longest, which nobody else can claim until it is given back.
    async fn claim(&self) -> Result<Option<ClaimedJob>, StorageError>;
    async fn finish(&self, job: Uuid) -> Result<(), StorageError>;
    /// Gives the job back for another attempt, or gives up after [`MAX_ATTEMPTS`].
    async fn fail(&self, job: Uuid, error: &str) -> Result<(), StorageError>;
    /// Gives an unfinished job back without counting an attempt.
    async fn release(&self, job: Uuid) -> Result<(), StorageError>;
    /// Gives back every running job, and returns how many there were. Meant for startup, when
    /// they are what a crash interrupted.
    async fn release_all(&self) -> Result<u64, StorageError>;
}

//! Which languages a course can be read in, and the queue of translations to make.

use std::collections::BTreeMap;

use async_trait::async_trait;
use chrono::{DateTime, Utc};

use crate::storage::StorageError;

/// Languages of the Academy, the first being the one content is written in.
pub const LANGUAGES: [&str; 4] = ["en", "pt-BR", "es", "fr"];

/// How much of a course exists, and how much is translated.
#[derive(Debug, Clone, Default)]
pub struct TranslationCoverage {
    pub lessons: i64,
    pub questions: i64,
    /// For each language the course's own title is translated into.
    pub translated: BTreeMap<String, TranslatedCounts>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct TranslatedCounts {
    pub lessons: i64,
    pub questions: i64,
}

impl TranslationCoverage {
    /// English, then the languages in which nothing is left to translate.
    pub fn available(&self) -> Vec<String> {
        let complete = self.translated.iter().filter(|(language, counts)| {
            *language != LANGUAGES[0]
                && counts.lessons >= self.lessons
                && counts.questions >= self.questions
        });
        let complete = complete.map(|(language, _)| language.clone());
        std::iter::once(LANGUAGES[0].to_owned())
            .chain(complete)
            .collect()
    }
}

#[derive(Debug, Clone)]
pub struct TranslationJob {
    pub language: String,
    /// `pending`, `running`, `done` or `failed`.
    pub status: String,
    pub attempts: i32,
    /// Names the fields that could not be translated.
    pub error: Option<String>,
    pub updated_at: DateTime<Utc>,
}

#[async_trait]
pub trait CourseTranslationRepository: Send + Sync {
    /// `None` when there is no such course.
    async fn coverage(&self, slug: &str) -> Result<Option<TranslationCoverage>, StorageError>;
    async fn jobs(&self, slug: &str) -> Result<Vec<TranslationJob>, StorageError>;
    /// Asking again restarts the job; translating skips what has not changed.
    async fn enqueue(
        &self,
        slug: &str,
        language: &str,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn available(translated: &[(&str, i64, i64)]) -> Vec<String> {
        let translated = translated.iter().map(|(language, lessons, questions)| {
            let counts = TranslatedCounts {
                lessons: *lessons,
                questions: *questions,
            };
            ((*language).to_owned(), counts)
        });
        TranslationCoverage {
            lessons: 2,
            questions: 1,
            translated: translated.collect(),
        }
        .available()
    }

    #[test]
    fn a_language_counts_once_everything_is_translated() {
        assert_eq!(available(&[]), ["en"]);
        assert_eq!(available(&[("pt-BR", 0, 0)]), ["en"], "only the title");
        assert_eq!(available(&[("pt-BR", 1, 1)]), ["en"], "a lesson is missing");
        assert_eq!(available(&[("pt-BR", 2, 0)]), ["en"], "a quiz is missing");
        assert_eq!(
            available(&[("pt-BR", 2, 1), ("es", 2, 1), ("en", 2, 1)]),
            ["en", "es", "pt-BR"]
        );
    }
}

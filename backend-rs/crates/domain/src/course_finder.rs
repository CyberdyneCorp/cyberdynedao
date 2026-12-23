//! Finds the courses and lessons that cover a topic, by the similarity of embedded texts.

use async_trait::async_trait;
use uuid::Uuid;

use crate::ai_chat::ChatError;
use crate::ai_chat::llm::ProviderError;
use crate::storage::StorageError;

/// Tuned for the offline word-overlap embedding, where a genuine hit scores 0.2 to 0.5 and an
/// unrelated text at most about 0.15. Real embeddings score genuine hits far higher.
pub const RELEVANCE_THRESHOLD: f64 = 0.18;

/// What was read from a photographed question.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScanQuery {
    pub question: String,
    pub subject: Option<String>,
    pub keywords: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogEntry {
    pub course_slug: String,
    /// `None` for the course itself.
    pub lesson_id: Option<Uuid>,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CourseMatch {
    pub course_slug: String,
    pub lesson_id: Option<Uuid>,
    pub score: f64,
    pub match_reason: String,
}

#[derive(Debug, thiserror::Error)]
pub enum FinderError {
    #[error(transparent)]
    Provider(#[from] ProviderError),
    #[error(transparent)]
    Storage(#[from] StorageError),
}

/// Published courses and their lessons, as texts to index.
#[async_trait]
pub trait CatalogTexts: Send + Sync {
    async fn entries(&self) -> Result<Vec<CatalogEntry>, StorageError>;
}

/// Zero when a vector is empty or null, or when the sizes differ.
pub fn cosine(a: &[f64], b: &[f64]) -> f64 {
    if a.is_empty() || a.len() != b.len() {
        return 0.0;
    }
    let (mut dot, mut norm_a, mut norm_b) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        dot += x * y;
        norm_a += x * x;
        norm_b += y * y;
    }
    if norm_a <= 0.0 || norm_b <= 0.0 {
        return 0.0;
    }
    dot / (f64::sqrt(norm_a) * f64::sqrt(norm_b))
}

/// The `top_k` best entries at or above the threshold, best first.
pub fn rank_matches(
    query: &[f64],
    entries: &[(CatalogEntry, Vec<f64>)],
    top_k: usize,
    threshold: f64,
) -> Vec<CourseMatch> {
    let mut scored: Vec<(f64, &CatalogEntry)> = entries
        .iter()
        .map(|(entry, vector)| (cosine(query, vector), entry))
        .filter(|(score, _)| *score >= threshold)
        .collect();
    scored.sort_by(|a, b| b.0.total_cmp(&a.0));
    scored.truncate(top_k);
    scored
        .into_iter()
        .map(|(score, entry)| CourseMatch {
            course_slug: entry.course_slug.clone(),
            lesson_id: entry.lesson_id,
            score,
            match_reason: match_reason(entry),
        })
        .collect()
}

fn match_reason(entry: &CatalogEntry) -> String {
    let kind = if entry.lesson_id.is_some() {
        "lesson"
    } else {
        "course"
    };
    format!("matched {kind}: {}", entry.text)
}

impl From<FinderError> for ChatError {
    fn from(error: FinderError) -> Self {
        match error {
            FinderError::Provider(error) => error.into(),
            FinderError::Storage(error) => error.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(slug: &str, lesson_id: Option<Uuid>) -> CatalogEntry {
        CatalogEntry {
            course_slug: slug.to_owned(),
            lesson_id,
            text: slug.to_owned(),
        }
    }

    #[test]
    fn cosine_compares_directions() {
        assert!((cosine(&[1.0, 2.0, 3.0], &[1.0, 2.0, 3.0]) - 1.0).abs() < 1e-9);
        assert_eq!(cosine(&[1.0, 0.0], &[0.0, 1.0]), 0.0);
    }

    #[test]
    fn cosine_of_unusable_vectors_is_zero() {
        for (a, b) in [
            (vec![], vec![1.0]),
            (vec![1.0], vec![]),
            (vec![0.0, 0.0], vec![1.0, 1.0]),
            (vec![1.0], vec![1.0, 2.0]),
        ] {
            assert_eq!(cosine(&a, &b), 0.0);
        }
    }

    #[test]
    fn matches_are_sorted_filtered_and_capped() {
        let entries = vec![
            (entry("low", None), vec![0.1, 1.0]),
            (entry("best", None), vec![1.0, 0.0]),
            (entry("mid", None), vec![1.0, 1.0]),
            (entry("good", None), vec![1.0, 0.2]),
        ];
        let found = rank_matches(&[1.0, 0.0], &entries, 2, 0.5);
        let slugs: Vec<_> = found.iter().map(|m| m.course_slug.as_str()).collect();
        assert_eq!(slugs, ["best", "good"]);
        assert_eq!(rank_matches(&[1.0, 0.0], &entries, 9, 0.5).len(), 3);
    }

    #[test]
    fn the_reason_names_the_kind_of_entry() {
        let lesson = Uuid::from_u128(1);
        let entries = vec![
            (entry("c", None), vec![1.0]),
            (entry("l", Some(lesson)), vec![1.0]),
        ];
        let found = rank_matches(&[1.0], &entries, 5, 0.1);
        assert_eq!(found[0].match_reason, "matched course: c");
        assert_eq!(found[1].match_reason, "matched lesson: l");
        assert_eq!(found[1].lesson_id, Some(lesson));
    }

    #[test]
    fn relevance_threshold_is_sane() {
        const { assert!(RELEVANCE_THRESHOLD > 0.0 && RELEVANCE_THRESHOLD < 1.0) };
    }
}

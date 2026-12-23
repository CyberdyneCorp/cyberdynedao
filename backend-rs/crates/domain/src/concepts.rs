//! Concept cards: short, searchable ideas that link back to the lessons teaching them.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::storage::StorageError;
use crate::text::{is_kebab_case, quoted};

const MAX_TITLE: usize = 160;
const MAX_DOMAIN: usize = 64;

#[derive(Debug, Clone, PartialEq)]
pub struct Concept {
    pub id: Uuid,
    pub slug: String,
    pub title: String,
    pub domain: String,
    /// Markdown.
    pub summary: String,
    pub formula: Option<String>,
    pub related_lesson_ids: Vec<Uuid>,
    pub related_course_slugs: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}

/// What an editor supplies.
#[derive(Debug, Clone, Default)]
pub struct ConceptDraft {
    pub slug: String,
    pub title: String,
    pub domain: String,
    pub summary: String,
    pub formula: Option<String>,
    pub related_lesson_ids: Vec<Uuid>,
    pub related_course_slugs: Vec<String>,
}

#[derive(Debug, Default)]
pub struct ConceptPage {
    pub items: Vec<Concept>,
    /// Opaque; continues after the last item.
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConceptFilter {
    /// Case-insensitive substring of the title or summary.
    pub query: Option<String>,
    pub domain: Option<String>,
    pub cursor: Option<String>,
    pub limit: i64,
}

#[derive(Debug, thiserror::Error)]
pub enum ConceptError {
    #[error("concept {} not found", quoted(.0))]
    NotFound(String),
    #[error("concept {} already exists", quoted(.0))]
    Duplicate(String),
    #[error("{0}")]
    Invalid(String),
    #[error(transparent)]
    Storage(#[from] StorageError),
}

impl Concept {
    pub fn new(draft: ConceptDraft, now: DateTime<Utc>) -> Result<Self, ConceptError> {
        let concept = Self {
            id: Uuid::new_v4(),
            slug: draft.slug.trim().to_owned(),
            title: draft.title.trim().to_owned(),
            domain: draft.domain.trim().to_owned(),
            summary: draft.summary.trim().to_owned(),
            formula: draft
                .formula
                .filter(|f| !f.is_empty())
                .map(|f| f.trim().to_owned()),
            related_lesson_ids: draft.related_lesson_ids,
            related_course_slugs: draft.related_course_slugs,
            created_at: now,
            updated_at: Some(now),
        };
        concept.validate()?;
        Ok(concept)
    }

    fn validate(&self) -> Result<(), ConceptError> {
        let problem = if !is_kebab_case(&self.slug) {
            format!(
                "slug must be kebab-case ([a-z0-9-]), got {}",
                quoted(&self.slug)
            )
        } else if !(1..=MAX_TITLE).contains(&self.title.chars().count()) {
            format!("title must be 1..{MAX_TITLE} chars")
        } else if !(1..=MAX_DOMAIN).contains(&self.domain.chars().count()) {
            format!("domain must be 1..{MAX_DOMAIN} chars")
        } else if self.summary.is_empty() {
            "summary cannot be empty".to_owned()
        } else {
            return Ok(());
        };
        Err(ConceptError::Invalid(problem))
    }
}

#[async_trait]
pub trait ConceptRepository: Send + Sync {
    async fn get(&self, slug: &str) -> Result<Concept, ConceptError>;
    /// Ordered by slug.
    async fn list(&self, filter: ConceptFilter) -> Result<ConceptPage, ConceptError>;
    async fn create(&self, concept: &Concept) -> Result<(), ConceptError>;
    async fn update(&self, concept: &Concept) -> Result<(), ConceptError>;
    async fn delete(&self, slug: &str) -> Result<(), ConceptError>;
}

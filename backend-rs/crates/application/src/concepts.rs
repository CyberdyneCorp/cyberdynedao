//! Browsing and authoring the concepts library.

use chrono::Utc;
use cyberdyne_domain::concepts::{
    Concept, ConceptDraft, ConceptError, ConceptFilter, ConceptPage, ConceptRepository,
};

const MAX_LIMIT: i64 = 100;

pub async fn list(
    repository: &dyn ConceptRepository,
    filter: ConceptFilter,
) -> Result<ConceptPage, ConceptError> {
    let limit = filter.limit.clamp(1, MAX_LIMIT);
    repository.list(ConceptFilter { limit, ..filter }).await
}

pub async fn create(
    repository: &dyn ConceptRepository,
    draft: ConceptDraft,
) -> Result<Concept, ConceptError> {
    let concept = Concept::new(draft, Utc::now())?;
    repository.create(&concept).await?;
    Ok(concept)
}

/// Replaces everything but the concept's identity: its slug, id and creation time.
pub async fn update(
    repository: &dyn ConceptRepository,
    slug: &str,
    draft: ConceptDraft,
) -> Result<Concept, ConceptError> {
    let existing = repository.get(slug).await?;
    let replacement = Concept::new(
        ConceptDraft {
            slug: slug.to_owned(),
            ..draft
        },
        Utc::now(),
    )?;
    let concept = Concept {
        id: existing.id,
        created_at: existing.created_at,
        ..replacement
    };
    repository.update(&concept).await?;
    Ok(concept)
}

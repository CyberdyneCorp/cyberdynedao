#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use chrono::Utc;
use cyberdyne_application::concepts;
use cyberdyne_domain::concepts::{
    Concept, ConceptDraft, ConceptError, ConceptFilter, ConceptPage, ConceptRepository,
};

#[derive(Default)]
struct FakeRepository {
    by_slug: Mutex<HashMap<String, Concept>>,
    filters: Mutex<Vec<ConceptFilter>>,
}

#[async_trait]
impl ConceptRepository for FakeRepository {
    async fn get(&self, slug: &str) -> Result<Concept, ConceptError> {
        let found = self.by_slug.lock().unwrap().get(slug).cloned();
        found.ok_or_else(|| ConceptError::NotFound(slug.to_owned()))
    }

    async fn list(&self, filter: ConceptFilter) -> Result<ConceptPage, ConceptError> {
        self.filters.lock().unwrap().push(filter);
        Ok(ConceptPage::default())
    }

    async fn create(&self, concept: &Concept) -> Result<(), ConceptError> {
        self.by_slug
            .lock()
            .unwrap()
            .insert(concept.slug.clone(), concept.clone());
        Ok(())
    }

    async fn update(&self, concept: &Concept) -> Result<(), ConceptError> {
        self.create(concept).await
    }

    async fn delete(&self, _: &str) -> Result<(), ConceptError> {
        unimplemented!("not used")
    }
}

fn draft(slug: &str, title: &str) -> ConceptDraft {
    ConceptDraft {
        slug: slug.to_owned(),
        title: title.to_owned(),
        domain: "Electronics".to_owned(),
        summary: "V = I·R".to_owned(),
        ..ConceptDraft::default()
    }
}

#[test]
fn new_concept_validates_and_trims() {
    let with_formula = ConceptDraft {
        formula: Some(" V=IR ".to_owned()),
        ..draft("ohms-law", "  Ohm's Law  ")
    };
    let concept = Concept::new(with_formula, Utc::now()).unwrap();
    assert_eq!(concept.title, "Ohm's Law");
    assert_eq!(concept.formula.as_deref(), Some("V=IR"));
    assert!(concept.updated_at.is_some());
}

#[test]
fn new_concept_rejects_bad_fields() {
    let empty_summary = ConceptDraft {
        summary: "   ".to_owned(),
        ..draft("x", "t")
    };
    for (bad, message) in [
        (
            draft("Ohms Law", "t"),
            "slug must be kebab-case ([a-z0-9-]), got 'Ohms Law'",
        ),
        (draft("x", "  "), "title must be 1..160 chars"),
        (empty_summary, "summary cannot be empty"),
    ] {
        assert_eq!(
            Concept::new(bad, Utc::now()).unwrap_err().to_string(),
            message
        );
    }
}

#[tokio::test]
async fn list_clamps_the_limit() {
    let repository = FakeRepository::default();
    for limit in [9999, 0] {
        let filter = ConceptFilter {
            limit,
            ..ConceptFilter::default()
        };
        concepts::list(&repository, filter).await.unwrap();
    }
    let limits: Vec<i64> = repository
        .filters
        .lock()
        .unwrap()
        .iter()
        .map(|f| f.limit)
        .collect();
    assert_eq!(limits, [100, 1]);
}

#[tokio::test]
async fn update_preserves_identity() {
    let repository = FakeRepository::default();
    let original = concepts::create(&repository, draft("kvl", "KVL"))
        .await
        .unwrap();
    // The slug in the body is ignored: the path names the concept.
    let changed = draft("other", "Kirchhoff Voltage Law");
    let updated = concepts::update(&repository, "kvl", changed).await.unwrap();
    assert_eq!(
        (updated.id, updated.created_at),
        (original.id, original.created_at)
    );
    assert_eq!(
        (updated.slug.as_str(), updated.title.as_str()),
        ("kvl", "Kirchhoff Voltage Law")
    );
}

use async_trait::async_trait;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE;
use chrono::{DateTime, Utc};
use cyberdyne_domain::concepts::{
    Concept, ConceptError, ConceptFilter, ConceptPage, ConceptRepository,
};
use sqlx::FromRow;
use sqlx::types::Json;
use uuid::Uuid;

use super::json_text;
use crate::database::UnitOfWork;

pub struct PgConceptRepository(pub UnitOfWork);

#[derive(FromRow)]
struct Row {
    id: Uuid,
    slug: String,
    title: String,
    domain: String,
    summary: String,
    formula: Option<String>,
    related_lesson_ids: Json<Vec<Uuid>>,
    related_course_slugs: Json<Vec<String>>,
    created_at: DateTime<Utc>,
    updated_at: Option<DateTime<Utc>>,
}

impl From<Row> for Concept {
    fn from(row: Row) -> Self {
        Self {
            id: row.id,
            slug: row.slug,
            title: row.title,
            domain: row.domain,
            summary: row.summary,
            formula: row.formula,
            related_lesson_ids: row.related_lesson_ids.0,
            related_course_slugs: row.related_course_slugs.0,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

/// An unreadable cursor is ignored, which restarts from the first page.
fn decode_cursor(cursor: &str) -> Option<String> {
    String::from_utf8(URL_SAFE.decode(cursor).ok()?).ok()
}

#[async_trait]
impl ConceptRepository for PgConceptRepository {
    async fn get(&self, slug: &str) -> Result<Concept, ConceptError> {
        let query = sqlx::query_as::<_, Row>("SELECT * FROM concepts WHERE slug = $1").bind(slug);
        let row = self
            .0
            .run(async |db| query.fetch_optional(db).await)
            .await?;
        row.map(Concept::from)
            .ok_or_else(|| ConceptError::NotFound(slug.to_owned()))
    }

    async fn list(&self, filter: ConceptFilter) -> Result<ConceptPage, ConceptError> {
        let needle = filter
            .query
            .filter(|q| !q.is_empty())
            .map(|q| format!("%{}%", q.to_lowercase()));
        // One extra row tells whether another page follows.
        let query = sqlx::query_as::<_, Row>(
            "SELECT * FROM concepts
             WHERE ($1::text IS NULL OR domain = $1)
               AND ($2::text IS NULL OR lower(title) LIKE $2 OR lower(summary) LIKE $2)
               AND ($3::text IS NULL OR slug > $3)
             ORDER BY slug LIMIT $4",
        )
        .bind(filter.domain)
        .bind(needle)
        .bind(filter.cursor.as_deref().and_then(decode_cursor))
        .bind(filter.limit + 1);
        let mut rows = self.0.run(async |db| query.fetch_all(db).await).await?;

        let has_more = rows.len() as i64 > filter.limit;
        rows.truncate(filter.limit as usize);
        let next_cursor = rows
            .last()
            .filter(|_| has_more)
            .map(|row| URL_SAFE.encode(&row.slug));
        Ok(ConceptPage {
            items: rows.into_iter().map(Concept::from).collect(),
            next_cursor,
        })
    }

    async fn create(&self, concept: &Concept) -> Result<(), ConceptError> {
        let query = sqlx::query(
            "INSERT INTO concepts (id, slug, title, domain, summary, formula, related_lesson_ids,
                                   related_course_slugs, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7::json, $8::json, $9, $10)
             ON CONFLICT (slug) DO NOTHING",
        )
        .bind(concept.id)
        .bind(&concept.slug)
        .bind(&concept.title)
        .bind(&concept.domain)
        .bind(&concept.summary)
        .bind(&concept.formula)
        .bind(json_text(&concept.related_lesson_ids))
        .bind(json_text(&concept.related_course_slugs))
        .bind(concept.created_at)
        .bind(concept.updated_at);
        match self
            .0
            .run(async |db| query.execute(db).await)
            .await?
            .rows_affected()
        {
            0 => Err(ConceptError::Duplicate(concept.slug.clone())),
            _ => Ok(()),
        }
    }

    async fn update(&self, concept: &Concept) -> Result<(), ConceptError> {
        let query = sqlx::query(
            "UPDATE concepts SET title = $2, domain = $3, summary = $4, formula = $5,
                    related_lesson_ids = $6::json, related_course_slugs = $7::json, updated_at = $8
             WHERE slug = $1",
        )
        .bind(&concept.slug)
        .bind(&concept.title)
        .bind(&concept.domain)
        .bind(&concept.summary)
        .bind(&concept.formula)
        .bind(json_text(&concept.related_lesson_ids))
        .bind(json_text(&concept.related_course_slugs))
        .bind(concept.updated_at);
        match self
            .0
            .run(async |db| query.execute(db).await)
            .await?
            .rows_affected()
        {
            0 => Err(ConceptError::NotFound(concept.slug.clone())),
            _ => Ok(()),
        }
    }

    async fn delete(&self, slug: &str) -> Result<(), ConceptError> {
        let query = sqlx::query("DELETE FROM concepts WHERE slug = $1").bind(slug);
        match self
            .0
            .run(async |db| query.execute(db).await)
            .await?
            .rows_affected()
        {
            0 => Err(ConceptError::NotFound(slug.to_owned())),
            _ => Ok(()),
        }
    }
}
